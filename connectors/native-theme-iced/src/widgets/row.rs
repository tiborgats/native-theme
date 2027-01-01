//! The row painter (spec I8): a row of a list, a drop-down's list or a
//! side bar by its state, its fill, margin, corners and line cut by the
//! view; and a label shortened with "…" to the room it is given.

use iced_core::renderer::Quad;
use iced_core::text::{self, Difference, paragraph};
use iced_core::{Border, Color, Rectangle, border};
use native_theme::{
    IconStyle, PartStated, PartStyle, ResolvedTheme, RowEdge, TextStyle, WidgetState,
};

use super::mark::MarkPaint;
use crate::fade::{PartFades, PartMoves};
use crate::opacity::{ink, undone};
use crate::paint::bar::Bar;
use crate::paint::{Look, paint_part};
use crate::styles::{composite_over, faint_label, keeps_chosen_label};
use crate::toolkit::styles::{Faint, faded, faded_as_one};
use crate::{Mapped, fill_of, text_color_of};

/// The ellipsis a shortened label ends in.
const ELLIPSIS: &str = "\u{2026}";

/// The pointer's and the focus's flags.
pub(super) const PASSING: WidgetState = WidgetState::HOVER
    .union(WidgetState::HOVER_WITHIN)
    .union(WidgetState::PRESSED)
    .union(WidgetState::FOCUSED)
    .union(WidgetState::FOCUS_VISIBLE);

/// The height of a menu's row whose line and padding are `content` high:
/// `menu.item(NONE)`'s height (the first of `height`), exact at a text
/// scale of 1 or less and grown above it to hold the content; else at least
/// its least height (the second), grown to the content; else the content.
pub(super) fn menu_row_height(height: [Option<f32>; 2], content: f32, scale: f32) -> f32 {
    match height {
        [Some(h), _] if scale.is_finite() && scale > 1.0 => h.max(content.ceil()),
        [Some(h), _] => h,
        [None, Some(min)] => min.max(content),
        [None, None] => content,
    }
}

/// `state` as a part is asked with it: a disabled part takes the pointer's
/// flags only where its kind behaves as Qt's (`behaves`, by its widget's
/// `interaction`: kde-breeze, whose disabled rows light up under the
/// pointer); elsewhere the rules for `HOVER` and `PRESSED`, stated
/// for the parts that answer, would light up one that does not.
pub(crate) fn pointed(state: WidgetState, behaves: bool) -> WidgetState {
    if behaves || !state.contains(WidgetState::DISABLED) {
        return state;
    }
    state.difference(
        WidgetState::HOVER
            .union(WidgetState::HOVER_WITHIN)
            .union(WidgetState::PRESSED),
    )
}

/// What [`paint_row`] draws of a row in one state, read once from its part
/// ([`RowLook::of`]).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct RowLook {
    /// The highlight's fill, line, corners and shadows.
    look: Look,
    /// The margin between the row's edge and its highlight, top, right,
    /// bottom, left, on each side the part states one.
    margin: [Option<f32>; 4],
    /// Whether the part states its corners: then the whole highlight is
    /// drawn, rounded by them, and the view's clip cuts it.
    pub(crate) corners: bool,
    /// The label's colour, where its text style states one.
    text: Option<Color>,
    /// The bar at its start, where it has one.
    bar: Option<Bar>,
}

/// The bar at the start of a row asked with `state` of a widget asked with
/// `always` beside its own flags, `part` its style by state at `home`; in a
/// disabled widget at [`part_opacity`]'s.
///
/// # Errors
///
/// [`crate::Unmapped`] at `home` where the painter cannot draw it.
pub(crate) fn selection_bar(
    r: &ResolvedTheme,
    always: WidgetState,
    state: WidgetState,
    part: impl Fn(WidgetState) -> PartStyle,
    home: &'static str,
) -> Mapped<Option<Bar>> {
    match Bar::of(&part(state | always), home)? {
        Some(bar) => {
            let opacity = part_opacity(r, always, state, part, home)?;
            Ok(Some(bar.at_opacity(opacity)))
        }
        None => Ok(None),
    }
}

impl RowLook {
    /// The look of the row `part` at `home`, its label `label`.
    ///
    /// # Errors
    ///
    /// [`crate::Unmapped`] at `home` where the part states a value the
    /// painter cannot draw ([`Look::of`]).
    pub(crate) fn of(
        part: &PartStyle,
        home: &'static str,
        label: Option<&TextStyle>,
    ) -> Mapped<Self> {
        let side = |bit: PartStated, v: f32| part.stated.contains(bit).then_some(v);
        let m = &part.margin;
        Ok(Self {
            look: Look::of(part, home, None)?,
            margin: [
                side(PartStated::MARGIN_TOP, m.top),
                side(PartStated::MARGIN_RIGHT, m.right),
                side(PartStated::MARGIN_BOTTOM, m.bottom),
                side(PartStated::MARGIN_LEFT, m.left),
            ],
            corners: part.stated.contains(PartStated::CORNERS),
            text: label.and_then(text_color_of),
            bar: None,
        })
    }

    /// This row with `bar` at its start ([`selection_bar`]).
    pub(crate) fn with_bar(self, bar: Option<Bar>) -> Self {
        Self { bar, ..self }
    }

    /// Whether the row has a bar at its start.
    pub(crate) fn has_bar(&self) -> bool {
        self.bar.is_some()
    }

    /// Draws the bar at the start of `row`, where it has one, in its
    /// highlight ([`Self::highlight_box`]), at the right from right to left
    /// (`rtl`): over the highlight, so after every layer that is drawn in
    /// ([`over_the_parts`]).
    pub(crate) fn paint_bar<Renderer: iced_core::Renderer>(
        &self,
        renderer: &mut Renderer,
        row: Rectangle,
        rtl: bool,
    ) {
        if let Some(bar) = &self.bar {
            bar.paint(renderer, bar.beside(self.highlight_box(row), rtl));
        }
    }

    /// This row's highlight drawn at `opacity` ([`part_opacity`]).
    pub(crate) fn at_opacity(self, opacity: f32) -> Self {
        Self {
            look: self.look.at_opacity(opacity),
            ..self
        }
    }

    /// Whether the highlight draws anything.
    pub(crate) fn draws(&self) -> bool {
        self.look.draws()
    }

    /// The highlight alone, as a part that fills its box.
    pub(crate) fn fitted(self) -> Fitted {
        Fitted {
            look: self.look,
            corners: self.corners,
        }
    }

    /// The label's colour, where its style states one.
    pub(crate) fn text(&self) -> Option<Color> {
        self.text
    }

    /// Whether the highlight is a fill alone, with no corners of its own,
    /// no line and no shadow: one [`paint_fitted`] fills in a layer of its
    /// own where the part of it shown is lower or narrower than its rounded
    /// corners need ([`paint_square`]).
    #[cfg(test)]
    pub(crate) fn fills_alone(&self) -> bool {
        !self.corners
            && self.look.fill().is_some()
            && !self.look.draws_line()
            && !self.look.has_shadows()
    }

    /// The highlight.
    #[cfg(test)]
    pub(crate) fn highlight(&self) -> &Look {
        &self.look
    }

    /// This row with its highlight on the whole of it, its corners square
    /// (`list.striped_highlight_fills_row`).
    pub(crate) fn filling_row(&self) -> Self {
        Self {
            look: self.look.clone().with_radii([0.0; 4]),
            margin: [None; 4],
            corners: false,
            text: self.text,
            bar: self.bar.clone(),
        }
    }

    /// `row` inset by the margin on each side the part states one, as wide
    /// and as tall as `row` on a side it leaves unstated; no less than
    /// empty.
    pub(crate) fn highlight_box(&self, row: Rectangle) -> Rectangle {
        let [top, right, bottom, left] = self.margin;
        let mut inset = row;
        if let Some(top) = top {
            inset.y += top;
            inset.height -= top;
        }
        if let Some(bottom) = bottom {
            inset.height -= bottom;
        }
        if let Some(left) = left {
            inset.x += left;
            inset.width -= left;
        }
        if let Some(right) = right {
            inset.width -= right;
        }
        inset.width = inset.width.max(0.0);
        inset.height = inset.height.max(0.0);
        inset
    }
}

/// How the rows of a view change their highlights, or another part of theirs,
/// from one state's look to the next's.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct RowMoves {
    moves: PartMoves,
    /// A row whose highlight draws something: its box and its corners are
    /// those of a highlight on its way to one that draws nothing, which has
    /// none of its own.
    shape: RowLook,
}

impl RowMoves {
    /// The changes of the rows `part`, by state, in `states`, its transition
    /// and its fades stated at `homes` ([`PartMoves::of`]), `look` the row
    /// drawn in a state, none where nothing is; `None` where each change is
    /// at once, and where no state draws anything.
    pub(crate) fn of(
        r: &ResolvedTheme,
        homes: (&'static str, &'static str),
        states: &[WidgetState],
        part: impl Fn(WidgetState) -> PartStyle,
        look: impl Fn(WidgetState) -> Option<RowLook>,
    ) -> Option<Self> {
        let moves = PartMoves::of(r, homes, states.iter().copied(), part)?;
        let drawn = |state: &WidgetState| look(*state).filter(|row| row.look.draws());
        let shape = states.iter().find_map(drawn)?;
        Some(Self { moves, shape })
    }

    /// The changes alone, as [`PartFades::frame`] takes them.
    pub(crate) fn moves(&self) -> &PartMoves {
        &self.moves
    }

    /// Row `index` at `state` with its highlight on its way as `fades` has
    /// it, `look` the row drawn in a state, none where nothing is; `None`
    /// where it stands.
    pub(crate) fn between(
        &self,
        fades: &PartFades,
        (index, state): (usize, WidgetState),
        look: impl Fn(WidgetState) -> Option<RowLook>,
    ) -> Option<RowLook> {
        let shape = &self.shape;
        let way = fades.look(index, Some(&self.moves), state, |state| match look(state) {
            Some(row) => row.look,
            None => shape.look.clone().cleared(),
        })?;
        Some(match look(state) {
            Some(row) if row.look.draws() => RowLook { look: way, ..row },
            row => RowLook {
                look: way.in_shape_of(&shape.look),
                margin: shape.margin,
                corners: shape.corners,
                ..row.unwrap_or_else(|| shape.clone())
            },
        })
    }
}

/// What dims an item row's label and its icon: `colors.disabled_opacity`, a
/// row having no opacity of its own; `None` where nothing does. A platform
/// dims by one mechanism (platform-facts.md §2.1.6: GNOME by its opacity
/// alone, its disabled label the colour at rest), so a look the theme states
/// for the disabled label or icon, another than at rest, is the dimmed one
/// and takes no opacity. A label the theme letters as an enabled one, its
/// opacity 1 (material-3, windows-11, the macOS presets), takes
/// `colors.disabled_text` ([`faint_label`]), and an icon of one colour
/// beside it, stated no disabled look, does too.
///
/// Where the opacity dims the opaque fill under them as well
/// ([`Self::on`]), the label and an icon of one colour are faded as one with
/// it: each drawn in the opaque colour it has at the opacity over what lies
/// under the filled part. Faded over the faded fill instead they would show
/// it through, as a platform that fades the whole widget does not
/// (platform-facts.md §2.1.6). On no fill, on a translucent one over no
/// opaque one and on one with a disabled look of its own they are at the
/// opacity alone, as is an icon in its own colours.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Dim {
    /// The label's.
    pub(crate) label: Option<Faint>,
    /// The icon's opacity.
    icon: Option<f32>,
    /// The fill faded as one with them.
    fill: Option<DimmedFill>,
}

/// An opaque fill `colors.disabled_opacity` dims with what lies on it.
#[derive(Clone, Copy, Debug, PartialEq)]
struct DimmedFill {
    /// The fill as stated.
    color: Color,
    /// The opaque colour under the filled part, as drawn: the window's
    /// background and the fills of the parts between.
    ground: Color,
}

impl DimmedFill {
    /// What dims a label with the topmost fill among `layers`, the parts
    /// under it by state, the lowest first and the view's own, asked with
    /// `state`, a translucent one together with the opaque one under it:
    /// `None` where that fill is not dimmed ([`part_opacity`]) or is
    /// translucent over none that is, where there is none, and where the
    /// theme states no window background or a fill iced cannot draw, which
    /// the part's own look reports. The view's own part is a disabled one's where
    /// `view_disabled`, else an enabled one's, which is not dimmed.
    fn of<const N: usize>(
        r: &ResolvedTheme,
        state: WidgetState,
        view_disabled: bool,
        layers: impl Fn(WidgetState) -> [PartStyle; N],
    ) -> Option<Self> {
        let opacity = r.colors.disabled_opacity;
        if opacity >= 1.0 || !state.contains(WidgetState::DISABLED) {
            return None;
        }
        let home = "a disabled part";
        let base = resting(state);
        let [rest, off, now] = [base, base | WidgetState::DISABLED, state].map(layers);
        let mut ground = crate::to_color(r.colors.window.background?);
        let mut found = None;
        for (i, ((rest, off), now)) in rest.iter().zip(&off).zip(&now).enumerate() {
            let enabled = i == 0 && !view_disabled;
            let part = if enabled { rest } else { now };
            let Some(color) = fill_of(part, home).ok()?.filter(|fill| fill.a > 0.0) else {
                continue;
            };
            let dims = !enabled && alike(rest, off, home).ok()?;
            found = match found.filter(|_| dims && color.a < 1.0) {
                // A chosen row's translucent fill over the view's own.
                Some(Self { color: on, ground }) => Some(Self {
                    color: composite_over(color, on),
                    ground,
                }),
                None => (dims && color.a >= 1.0).then_some(Self { color, ground }),
            };
            let drawn = if dims { faded(color, opacity) } else { color };
            ground = composite_over(drawn, ground);
        }
        found
    }

    /// `color`, at full opacity, faded by `opacity` as one with the fill
    /// under it.
    fn fade(self, color: Color, opacity: f32) -> Color {
        faded_as_one(self.ground, self.color, color, opacity)
    }
}

impl Dim {
    /// What dims the rows of a widget asked with `always` beside their own
    /// flags, `label` and `icon` their styles by state: one answer for every
    /// row, which [`Self::on`] narrows for a selected one; nothing where
    /// `always` holds no `DISABLED`.
    /// A label that states no colour is taken in the body text's.
    pub(crate) fn of(
        r: &ResolvedTheme,
        always: WidgetState,
        label: impl Fn(WidgetState) -> TextStyle,
        icon: impl Fn(WidgetState) -> IconStyle,
    ) -> Self {
        if !always.contains(WidgetState::DISABLED) {
            return Self::default();
        }
        let [rest, off] = [WidgetState::NONE, WidgetState::DISABLED];
        let paint = |state| MarkPaint::of(&icon(state));
        Self {
            label: faint_label(r, label),
            icon: (paint(off) == paint(rest)).then_some(r.colors.disabled_opacity),
            fill: None,
        }
    }

    /// [`Self::of`] for an icon alone, beside a label its widget dims itself:
    /// one in that label's colour is dimmed with it.
    pub(crate) fn of_icon(
        r: &ResolvedTheme,
        always: WidgetState,
        icon: impl Fn(WidgetState) -> IconStyle,
    ) -> Self {
        Self {
            label: None,
            ..Self::of(r, always, |_| TextStyle::default(), icon)
        }
    }

    /// This on a part of a disabled view asked with `state`, `layers` the
    /// parts drawn there by state, the view's own first and each over the
    /// one before: with the opaque fill it is dimmed with, and a chosen
    /// part's label taking no `colors.disabled_text` where that could hardly
    /// be read on its fill ([`keeps_chosen_label`]).
    pub(crate) fn on<const N: usize>(
        self,
        r: &ResolvedTheme,
        state: WidgetState,
        layers: impl Fn(WidgetState) -> [PartStyle; N],
    ) -> Self {
        let on = Self {
            fill: DimmedFill::of(r, state, true, &layers),
            ..self
        };
        match self.label {
            Some(Faint::Color(_)) if keeps_chosen_label(r, state, layers) => {
                Self { label: None, ..on }
            }
            _ => on,
        }
    }

    /// [`Self::on`] for a disabled part of an enabled view, whose own part is
    /// not dimmed and which is never chosen.
    pub(crate) fn on_enabled<const N: usize>(
        self,
        r: &ResolvedTheme,
        state: WidgetState,
        layers: impl Fn(WidgetState) -> [PartStyle; N],
    ) -> Self {
        Self {
            fill: DimmedFill::of(r, state, false, layers),
            ..self
        }
    }

    /// `color`, the label's at the opacity drawn at now, dimmed.
    pub(crate) fn ink(self, color: Color) -> Color {
        match (self.label, self.fill) {
            (Some(Faint::Color(disabled)), _) => ink(disabled),
            (Some(Faint::Opacity(opacity)), Some(fill)) => ink(fill.fade(undone(color), opacity)),
            (Some(faint), None) => faint.ink(color),
            (None, _) => color,
        }
    }

    /// `paint`, the icon's, dimmed, for an icon in `text`'s place, the
    /// label's colour undimmed at the opacity drawn at now, or in its own
    /// colours where that is `None`. One in the label's colour, the theme
    /// stating none for it, is dimmed as the label is: a disabled label's own
    /// colour is the icon's too.
    pub(crate) fn icon(self, paint: MarkPaint, text: Option<Color>) -> MarkPaint {
        let as_label = text.is_some() && paint.color.is_none();
        if let (Some(Faint::Color(disabled)), Some(_), Some(_)) = (self.label, self.icon, text) {
            return MarkPaint {
                color: Some(disabled),
                ..paint
            };
        }
        let dim = self.icon.filter(|_| !as_label || self.label.is_some());
        match (text, dim, self.fill) {
            (Some(text), Some(opacity), Some(fill)) => {
                let whole = undone(paint.over(text));
                let own = match paint.opacity {
                    Some(own) => faded(whole, own),
                    None => whole,
                };
                MarkPaint {
                    color: Some(fill.fade(own, opacity)),
                    opacity: None,
                    ..paint
                }
            }
            _ => paint.dimmed(dim),
        }
    }
}

/// `state` without the pointer's, the focus's and the disabled flag.
fn resting(state: WidgetState) -> WidgetState {
    state.difference(PASSING).difference(WidgetState::DISABLED)
}

/// Whether the part `off`, a disabled one, looks as `rest` does, the one at
/// rest.
///
/// # Errors
///
/// [`crate::Unmapped`] at `home` where the part is one iced cannot draw.
fn alike(rest: &PartStyle, off: &PartStyle, home: &'static str) -> Mapped<bool> {
    Ok(Look::of(rest, home, None)? == Look::of(off, home, None)?)
}

/// The colour of a text of a widget asked with `always` beside its own flags,
/// `label` its style by state: the stated one, dimmed in a disabled widget as
/// [`Dim`] says, the window's text, which iced letters it in, where the
/// style states none; `None` where it states none and nothing dims it.
pub(crate) fn label_color(
    r: &ResolvedTheme,
    always: WidgetState,
    label: impl Fn(WidgetState) -> TextStyle,
) -> Option<Color> {
    let stated = text_color_of(&label(always));
    let off = always.contains(WidgetState::DISABLED);
    match off.then(|| faint_label(r, label)).flatten() {
        Some(faint) => stated
            .or_else(|| r.colors.window.foreground.map(crate::to_color))
            .map(|color| faint.ink(color)),
        None => stated,
    }
}

/// The opacity a part in `state` of a widget asked with `always` beside its
/// own flags is drawn at, `part` its style by state:
/// `colors.disabled_opacity` where `always` holds `DISABLED` and the part
/// disabled looks as it does enabled, the rule [`Dim`] has for a label; else
/// 1, the look the theme states for the disabled part being the dimmed one.
/// The pointer and the focus change nothing in it.
///
/// # Errors
///
/// [`crate::Unmapped`] at `home` where the part is one iced cannot draw.
pub(crate) fn part_opacity(
    r: &ResolvedTheme,
    always: WidgetState,
    state: WidgetState,
    part: impl Fn(WidgetState) -> PartStyle,
    home: &'static str,
) -> Mapped<f32> {
    if !always.contains(WidgetState::DISABLED) {
        return Ok(1.0);
    }
    let base = resting(state);
    let off = part(base | WidgetState::DISABLED);
    Ok(if alike(&part(base), &off, home)? {
        r.colors.disabled_opacity
    } else {
        1.0
    })
}

/// The opacity a line of a widget asked with `always` beside its own flags is
/// drawn at, `color` its colour by state, as [`part_opacity`] gives a
/// part's.
///
/// # Errors
///
/// As `color` says.
pub(crate) fn line_opacity(
    r: &ResolvedTheme,
    always: WidgetState,
    color: impl Fn(WidgetState) -> Mapped<Option<Color>>,
) -> Mapped<f32> {
    let off = always.contains(WidgetState::DISABLED);
    Ok(
        if off && color(WidgetState::NONE)? == color(WidgetState::DISABLED)? {
            r.colors.disabled_opacity
        } else {
            1.0
        },
    )
}

/// The inside of the frame `bounds` whose line on each side is `lines`, top,
/// right, bottom, left.
pub(crate) fn inside(bounds: Rectangle, lines: [f32; 4]) -> Rectangle {
    let [top, right, bottom, left] = lines;
    Rectangle {
        x: bounds.x + left,
        y: bounds.y + top,
        width: (bounds.width - left - right).max(0.0),
        height: (bounds.height - top - bottom).max(0.0),
    }
}

/// `inset`, how far what lies in a frame stands in from it on each side, top,
/// right, bottom, left, where the frame's line there is `lines` wide: off a
/// line narrower than a logical pixel by one device pixel at least, in which
/// the line is drawn. iced snaps each side of a fill to the nearest pixel
/// edge (iced_wgpu 0.14.0 `shader/quad/solid.wgsl`, `solid_vs_main`), so a
/// fill up to a line half a pixel wide (the macOS presets') covered the
/// line's pixel at the right and at the bottom. Where no
/// [`window_scale`](crate::widgets::window_scale) states the scale, the
/// device pixel is scale 1's ([`crate::scale::current`]). As it is under
/// Qt's raster rule.
pub(crate) fn off_the_line(inset: [f32; 4], lines: [f32; 4]) -> [f32; 4] {
    if crate::scale::qt_raster() {
        return inset;
    }
    let scale = crate::scale::current();
    let mut inset = inset;
    for (side, line) in inset.iter_mut().zip(lines) {
        if line > 0.0 && line < 1.0 {
            *side = side.max(1.0 / scale);
        }
    }
    inset
}

/// The least radius that keeps a corner inside a corner rounded by `radius`
/// which it stands `x` and `y` in from: `radius` where the two meet, 0 where
/// a square corner stays inside the arc. The arc of that radius touches the
/// rounded corner's from within: with `a = radius - x` and `b = radius - y`
/// it solves `(a - r)² + (b - r)² = (radius - r)²`.
fn corner_within(radius: f32, x: f32, y: f32) -> f32 {
    let (a, b) = (radius - x, radius - y);
    if a <= 0.0 || b <= 0.0 || a * a + b * b <= radius * radius {
        return 0.0;
    }
    (a + b - radius - (2.0 * x * y).sqrt()).max(0.0)
}

/// The radii of the corners of `part`, top left, top right, bottom right,
/// bottom left, that keep it inside `frame`, the frame's inside, whose
/// corners are rounded by `radius` ([`corner_within`]). An edge meets the
/// frame's within half a pixel: a scrolled view rounds its translation to
/// whole pixels (iced_widget 0.14.2 `src/scrollable.rs`, `translation`), so
/// a row scrolled flush with the frame can lie that far off it; a
/// thousandth of a pixel more holds that case against f32's rounding.
fn radii_within(part: Rectangle, frame: Rectangle, radius: f32) -> [f32; 4] {
    let inset = |past: f32| if past <= 0.5 + 1e-3 { 0.0 } else { past };
    let top = inset(part.y - frame.y);
    let bottom = inset(frame.y + frame.height - part.y - part.height);
    let left = inset(part.x - frame.x);
    let right = inset(frame.x + frame.width - part.x - part.width);
    [(left, top), (right, top), (right, bottom), (left, bottom)]
        .map(|(x, y)| corner_within(radius, x, y))
}

/// Paints `look` on `bounds`, a part of a scroll bar of a view whose frame's
/// inside is `frame`, its corners rounded by `inner_radius`: each corner as
/// round as the part's own and at least as keeps it inside
/// ([`radii_within`]). What it draws in a layer of its own is cut to
/// `view`, what shows of the scroll area.
pub(crate) fn paint_inside<Renderer: iced_core::Renderer>(
    renderer: &mut Renderer,
    bounds: Rectangle,
    view: Rectangle,
    frame: Rectangle,
    inner_radius: f32,
    look: &Look,
) {
    let needed = radii_within(bounds, frame, inner_radius);
    if needed == [0.0; 4] {
        paint_part(renderer, bounds, look);
        return;
    }
    let [a, b, c, d] = look.radii();
    let [top_left, top_right, bottom_right, bottom_left] = needed;
    let radii = [
        a.max(top_left),
        b.max(top_right),
        c.max(bottom_right),
        d.max(bottom_left),
    ];
    let drawn = look.clone().with_radii(radii);
    paint_square(renderer, bounds, view, needed, drawn);
}

/// Paints `drawn`, a part's look, on `bounds`, its corners at least as
/// round as `needed`. iced draws a part no rounder than half its shorter
/// side: a fill alone, with no line and no shadow, that needs more is drawn
/// [`roomier`] and cut to `bounds` and to `view`, but for the strip of the
/// other side's corners, where those are round too ([`far_strip`]). A look
/// that draws nothing makes no layer ([`Look::draws`]), and none is made
/// outside `view`.
fn paint_square<Renderer: iced_core::Renderer>(
    renderer: &mut Renderer,
    bounds: Rectangle,
    view: Rectangle,
    needed: [f32; 4],
    drawn: Look,
) {
    if !drawn.draws() {
        return;
    }
    let fill_alone = !drawn.draws_line() && !drawn.has_shadows();
    let Some(roomier) = roomier(bounds, needed).filter(|_| fill_alone) else {
        paint_part(renderer, bounds, &drawn);
        return;
    };
    let mut cut = |part: Rectangle, drawn_on: Rectangle| {
        if let Some(clip) = part.intersection(&view) {
            renderer.with_layer(clip, |renderer| paint_part(renderer, drawn_on, &drawn));
        }
    };
    match far_strip(bounds, roomier, needed, drawn.radii()) {
        Some([near, strip, shape]) => {
            cut(near, roomier);
            cut(strip, shape);
        }
        None => cut(bounds, roomier),
    }
}

/// `bounds`, a part drawn on `roomier`, cut in two: what is drawn on
/// `roomier`; the strip along the side `roomier` grew at, as wide as the
/// corners `radii` rounds there; and the rectangle that strip is drawn on,
/// `bounds` shortened at each end to where the arc of `needed` there meets
/// the strip, so the strip's round corner goes on from the arc. `None` where
/// that side is square or needs corners itself, and where `roomier` grew at
/// two sides: there all of the part is drawn on `roomier`, square at the
/// sides it grew at.
fn far_strip(
    bounds: Rectangle,
    roomier: Rectangle,
    needed: [f32; 4],
    radii: [f32; 4],
) -> Option<[Rectangle; 3]> {
    let (wider, taller) = (roomier.width > bounds.width, roomier.height > bounds.height);
    if wider == taller {
        return None;
    }
    if taller {
        let turned = |r: Rectangle| Rectangle {
            x: r.y,
            y: r.x,
            width: r.height,
            height: r.width,
        };
        let corners = |[top_left, top_right, bottom_right, bottom_left]: [f32; 4]| {
            [top_left, bottom_left, bottom_right, top_right]
        };
        return far_strip(
            turned(bounds),
            turned(roomier),
            corners(needed),
            corners(radii),
        )
        .map(|parts| parts.map(turned));
    }
    let at_left = roomier.x < bounds.x;
    // The two corners at the side grown at, then the two at the other.
    let sides = |[top_left, top_right, bottom_right, bottom_left]: [f32; 4]| {
        let (left, right) = ([top_left, bottom_left], [top_right, bottom_right]);
        if at_left {
            [left, right]
        } else {
            [right, left]
        }
    };
    let [far, near] = sides(needed);
    let [own, _] = sides(radii);
    let width = (own.into_iter().fold(0.0, f32::max)).min(bounds.width / 2.0);
    if far != [0.0; 2] || width <= 0.0 {
        return None;
    }
    let rest = bounds.width - width;
    let [top, bottom] = near.map(|radius| {
        let past = (radius - rest).max(0.0);
        radius - (radius * radius - past * past).max(0.0).sqrt()
    });
    let part = |x: f32, width: f32| Rectangle { x, width, ..bounds };
    let (near, strip) = if at_left {
        (part(bounds.x + width, rest), part(bounds.x, width))
    } else {
        (part(bounds.x, rest), part(bounds.x + rest, width))
    };
    let shape = Rectangle {
        y: bounds.y + top,
        height: (bounds.height - top - bottom).max(0.0),
        ..bounds
    };
    Some([near, strip, shape])
}

/// Fills the part of `bounds` that `view` shows with `color`, a square part
/// of a view whose frame's inside is `frame`, its corners rounded by
/// `inner_radius`: a line of a grid, the corner between two bars; what of
/// it lies outside the frame's corners is left out. Nothing, and no layer
/// ([`Look::draws`]), in a clear one.
pub(crate) fn fill_inside<Renderer: iced_core::Renderer>(
    renderer: &mut Renderer,
    bounds: Rectangle,
    view: Rectangle,
    frame: Rectangle,
    inner_radius: f32,
    color: Color,
) {
    let Some(bounds) = bounds.intersection(&view).filter(|_| color.a > 0.0) else {
        return;
    };
    let needed = radii_within(bounds, frame, inner_radius);
    let [top_left, top_right, bottom_right, bottom_left] = needed;
    let quad = |bounds: Rectangle| Quad {
        bounds,
        border: Border {
            radius: border::Radius {
                top_left,
                top_right,
                bottom_right,
                bottom_left,
            },
            ..Border::default()
        },
        ..Quad::default()
    };
    match roomier(bounds, needed) {
        Some(roomier) => renderer.with_layer(bounds, |renderer| {
            renderer.fill_quad(quad(roomier), ink(color));
        }),
        None => renderer.fill_quad(quad(bounds), ink(color)),
    }
}

/// `bounds` grown, away from the corners `radii` rounds, to where each of
/// its sides is twice the largest radius, since iced draws a corner no
/// rounder than half the shorter side; `None` where it is that large.
fn roomier(bounds: Rectangle, radii: [f32; 4]) -> Option<Rectangle> {
    let [top_left, top_right, _, bottom_left] = radii;
    let least = 2.0 * radii.into_iter().fold(0.0, f32::max);
    if least <= bounds.width.min(bounds.height) {
        return None;
    }
    let wider = (least - bounds.width).max(0.0);
    let taller = (least - bounds.height).max(0.0);
    let at_left = top_left.max(bottom_left) > 0.0;
    let at_top = top_left.max(top_right) > 0.0;
    Some(Rectangle {
        x: if at_left { bounds.x } else { bounds.x - wider },
        y: if at_top { bounds.y } else { bounds.y - taller },
        width: bounds.width + wider,
        height: bounds.height + taller,
    })
}

/// `shown`, the part of `row` the view shows, pushed out on each side the
/// view cuts the row by as much as the row passes the view there, at most
/// `width`, so the view's clip hides the part of a line `width` wide drawn
/// on it that the view leaves out, as Breeze clips a row to its view, its
/// line with it. A side the row passes by no more than a thousandth of a
/// pixel is not cut.
fn past_the_cut(shown: Rectangle, row: Rectangle, width: f32) -> Rectangle {
    let out = |past: f32| if past > 1e-3 { past.min(width) } else { 0.0 };
    let top = out(shown.y - row.y);
    let bottom = out((row.y + row.height) - (shown.y + shown.height));
    let left = out(shown.x - row.x);
    let right = out((row.x + row.width) - (shown.x + shown.width));
    Rectangle {
        x: shown.x - left,
        y: shown.y - top,
        width: shown.width + left + right,
        height: shown.height + top + bottom,
    }
}

/// Paints the highlight of `row` in `look`, the row drawn in a view that
/// shows `view` of it and lies in a frame whose inside is `frame`, both in
/// the coordinates the row draws in, the inside's corners rounded by
/// `inner_radius`: the row inset by the part's margin
/// ([`RowLook::highlight_box`]). Where the part states its corners the
/// whole box is drawn, rounded by them, and the view's clip cuts it, as
/// Breeze clips a row to its view; elsewhere as [`paint_fitted`] draws it.
/// Nothing where the box lies outside the view.
pub(crate) fn paint_row<Renderer: iced_core::Renderer>(
    renderer: &mut Renderer,
    row: Rectangle,
    view: Rectangle,
    frame: Rectangle,
    inner_radius: f32,
    look: &RowLook,
) {
    paint_row_in(renderer, (row, row, false), view, frame, inner_radius, look);
}

/// [`paint_row`] of a table's cell or the rest of its row, `row` its rect:
/// below scale 1 a fill that reaches the cell's side fills the device rows
/// and columns of its span whole, as each device row of a row's fill is
/// wholly one row's (probe Q6, K508; [`crate::scale::with_item`]).
pub(crate) fn paint_cell<Renderer: iced_core::Renderer>(
    renderer: &mut Renderer,
    row: Rectangle,
    view: Rectangle,
    frame: Rectangle,
    inner_radius: f32,
    look: &RowLook,
) {
    paint_row_in(renderer, (row, row, true), view, frame, inner_radius, look);
}

/// [`paint_row`] of a list's or a side bar's item in `look`, or in `focus`
/// where given (the item's focus frame), its painting cut below scale 1 to
/// the item inset by the margins of `look`, the row's own highlight
/// ([`RowLook::highlight_box`]), on the sides it states them:
/// KDE's `QListView` clips there to the item's rect less 1 on each side,
/// snapped to device pixels (probe G9, K450: K267's focus rectangle;
/// K451: K310's hover box), which is kde-breeze's highlight box, its
/// margin 1 on every side (kde-more.md K150, kde.md U37); a theme whose
/// highlight states no margin is cut to the item's rect. A table clips a
/// cell's to the cell's rect (K449). The cut is made only where the
/// highlight states its clip (`PartClip::DevicePixelBox`, kde-breeze's
/// since K764), else the item is drawn as [`paint_row`] draws it.
pub(crate) fn paint_list_row<Renderer: iced_core::Renderer>(
    renderer: &mut Renderer,
    row: Rectangle,
    view: Rectangle,
    frame: Rectangle,
    inner_radius: f32,
    (look, focus): (&RowLook, Option<&RowLook>),
) {
    let clip = if look.look.clips() {
        look.highlight_box(row)
    } else {
        row
    };
    paint_row_in(
        renderer,
        (row, clip, false),
        view,
        frame,
        inner_radius,
        focus.unwrap_or(look),
    );
}

/// [`paint_row`] of `row`, its painting cut below scale 1 to the device
/// span of `clip` (rule CHILD), `clip` an item's rect where `item` says so
/// ([`crate::scale::with_item`]).
fn paint_row_in<Renderer: iced_core::Renderer>(
    renderer: &mut Renderer,
    (row, clip, item): (Rectangle, Rectangle, bool),
    view: Rectangle,
    frame: Rectangle,
    inner_radius: f32,
    look: &RowLook,
) {
    let highlight = look.highlight_box(row);
    let draw = || {
        if look.corners {
            if highlight.intersection(&view).is_some() {
                paint_part(renderer, highlight, &look.look);
            }
            return;
        }
        paint_fitted(renderer, highlight, view, frame, inner_radius, &look.look);
    };
    if item {
        crate::scale::with_item(clip, draw);
    } else {
        crate::scale::with_widget(clip, draw);
    }
}

/// The device row that holds a selected row's `edge`, the edge lying at `y`
/// in the coordinates the row draws in, at `scale`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct EdgeRow {
    /// The device row's top, in the coordinates the row draws in.
    pub(crate) top: f32,
    /// The device row's height, one device pixel in logical ones.
    pub(crate) height: f32,
    /// The share of the device row the selected row covers.
    pub(crate) cover: f32,
}

/// The device row holding `edge` of a selected row, the edge at `y` in the
/// coordinates the row draws in, at `scale`: the edge's place counted from
/// the window's top (`y` less the scroll areas' move, [`crate::scale::scrolled`])
/// times the scale, the cover the bottom edge's fractional part, 1 less the
/// top edge's. `None` where the edge lies on a device edge, or the device
/// row is the neighbour's: its centre in the neighbour (a cover below 1/2),
/// or on the edge at a top edge, where the tie goes to the upper row (probe
/// Q32, K747, K748, K751; a cover is told at whole hundredths, as
/// `ListWidget::selected_edge_fill` matches it).
pub(crate) fn edge_row(y: f32, scale: f32, edge: RowEdge) -> Option<EdgeRow> {
    if !(scale.is_finite() && scale > 0.0) {
        return None;
    }
    let moved = crate::scale::scrolled();
    let s = crate::scale::device_scale(scale);
    let place = s * f64::from(y - moved);
    let row = place.floor();
    let fraction = place - row;
    let cover = match edge {
        RowEdge::Bottom => fraction,
        RowEdge::Top => 1.0 - fraction,
        _ => return None,
    };
    let hundredths = (cover * 100.0).round();
    let holds = hundredths < 100.0
        && (hundredths > 50.0 || (hundredths == 50.0 && edge == RowEdge::Bottom));
    holds.then_some(EdgeRow {
        top: (row / s) as f32 + moved,
        height: (1.0 / s) as f32,
        cover: cover as f32,
    })
}

/// `bounds` with its top and bottom on the device rows it holds the
/// centres of at `scale`, a centre on an edge the upper row's
/// ([`crate::scale::on_device_pixels`]), its sides along x as they lie.
pub(crate) fn on_device_rows(bounds: Rectangle, scale: f32) -> Rectangle {
    let rows = crate::scale::on_device_pixels(bounds, scale);
    Rectangle {
        y: rows.y,
        height: rows.height,
        ..bounds
    }
}

/// What stands over a selected row's `cell` drawn as its highlight: each of
/// its two edge device rows ([`edge_row`]) in the colour `tint` gives for its
/// edge and cover, none where it gives none; inside `view`, along x on the
/// cell's device span below scale 1 ([`crate::scale::on_span`]).
pub(crate) fn edge_rows(
    cell: Rectangle,
    view: Rectangle,
    scale: f32,
    tint: impl Fn(RowEdge, f32) -> Option<native_theme::Color>,
) -> Vec<(Quad, Color)> {
    let span = crate::scale::on_span(cell, scale);
    [
        (RowEdge::Top, cell.y),
        (RowEdge::Bottom, cell.y + cell.height),
    ]
    .into_iter()
    .filter_map(|(edge, y)| {
        let row = edge_row(y, scale, edge)?;
        let color = tint(edge, row.cover)?;
        let bounds = Rectangle {
            x: span.x,
            y: row.top,
            width: span.width,
            height: row.height,
        };
        let quad = Quad {
            bounds: bounds.intersection(&view)?,
            snap: false,
            ..Quad::default()
        };
        Some((quad, ink(crate::to_color(color))))
    })
    .collect()
}

/// A part drawn in a framed view beside its rows' highlights: a row's own
/// part, a column header.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Fitted {
    pub(crate) look: Look,
    /// Whether the part states its corners, which are then drawn.
    pub(crate) corners: bool,
}

impl Fitted {
    /// The look of `part` at `home`.
    ///
    /// # Errors
    ///
    /// [`crate::Unmapped`] at `home` where the part states a value the
    /// painter cannot draw ([`Look::of`]).
    pub(crate) fn of(part: &PartStyle, home: &'static str) -> Mapped<Self> {
        Ok(Self {
            look: Look::of(part, home, None)?,
            corners: part.stated.contains(PartStated::CORNERS),
        })
    }

    /// This part drawn at `opacity` ([`part_opacity`]).
    pub(crate) fn at_opacity(self, opacity: f32) -> Self {
        Self {
            look: self.look.at_opacity(opacity),
            ..self
        }
    }

    /// This part as a row's highlight with no margin ([`RowMoves`]).
    pub(crate) fn as_row(&self) -> RowLook {
        RowLook {
            look: self.look.clone(),
            margin: [None; 4],
            corners: self.corners,
            text: None,
            bar: None,
        }
    }

    /// Whether the part is a fill alone, with no corners of its own, no
    /// line and no shadow: one [`paint_fitted`] fills in a layer of its own
    /// where the part of it shown is lower or narrower than its rounded
    /// corners need ([`paint_square`]).
    #[cfg(test)]
    pub(crate) fn fills_alone(&self) -> bool {
        !self.corners
            && self.look.fill().is_some()
            && !self.look.draws_line()
            && !self.look.has_shadows()
    }

    /// Paints the part on `bounds` by its own corners where it states them,
    /// else as [`paint_fitted`] does, below scale 1 cut to the device span of
    /// `bounds`, as an item view clips each item's painting to its rect and
    /// `QHeaderView` each section's (rule CHILD; K217; K454): two rows'
    /// stripes then never share a pixel, each device row wholly one row's
    /// (probe Q6, K508).
    pub(crate) fn paint<Renderer: iced_core::Renderer>(
        &self,
        renderer: &mut Renderer,
        bounds: Rectangle,
        view: Rectangle,
        frame: Rectangle,
        inner_radius: f32,
    ) {
        crate::scale::with_item(bounds, || {
            if self.corners {
                paint_part(renderer, bounds, &self.look);
            } else {
                paint_fitted(renderer, bounds, view, frame, inner_radius, &self.look);
            }
        });
    }
}

/// Whether the part of `bounds` that `view` shows has a corner rounded to
/// keep it inside `frame`, whose corners are rounded by `inner_radius`
/// ([`radii_within`]): only there may [`paint_fitted`] fill a part within
/// `bounds` in a layer of its own ([`paint_square`]), which iced draws over
/// all of the layer it was made in, so what stands over the part is drawn
/// in a layer made after it.
pub(crate) fn at_a_frames_corner(
    bounds: Rectangle,
    view: Rectangle,
    frame: Rectangle,
    inner_radius: f32,
) -> bool {
    bounds
        .intersection(&view)
        .is_some_and(|shown| radii_within(shown, frame, inner_radius) != [0.0; 4])
}

/// Draws `over` in a layer of its own cut to the view `clip` where
/// `cornered`, the parts under it lying at a corner of the frame, where a
/// fill may be drawn in a layer of its own ([`at_a_frames_corner`]), else
/// in the layer the parts were drawn in.
pub(crate) fn over_the_parts<Renderer: iced_core::Renderer>(
    renderer: &mut Renderer,
    cornered: bool,
    clip: Rectangle,
    over: impl FnOnce(&mut Renderer),
) {
    if cornered {
        renderer.with_layer(clip, over);
    } else {
        over(renderer);
    }
}

/// Paints `look`, of a part that states no corners, on the part of `bounds`
/// that `view` shows, its corners rounded as far as keeps it inside `frame`,
/// whose corners are rounded by `inner_radius` ([`radii_within`]), pushed past
/// each side the view cuts by at most the line's width. Nothing where
/// `bounds` lies outside the view.
fn paint_fitted<Renderer: iced_core::Renderer>(
    renderer: &mut Renderer,
    bounds: Rectangle,
    view: Rectangle,
    frame: Rectangle,
    inner_radius: f32,
    look: &Look,
) {
    let Some(shown) = bounds.intersection(&view) else {
        return;
    };
    let radii = radii_within(shown, frame, inner_radius);
    let drawn = look.clone().with_radii(radii);
    let bounds = past_the_cut(shown, bounds, drawn.line_width());
    paint_square(renderer, bounds, view, radii, drawn);
}

/// The longest start of `text`'s content, cut at a character's boundary,
/// that fits `room` with "…" after it, and the "…"; `None` where the whole
/// content fits. Shaped as `text` asks, on one line. Where not even "…"
/// fits, the "…" alone.
pub(crate) fn shortened<P: text::Paragraph>(
    text: text::Text<&str, P::Font>,
    room: f32,
) -> Option<String> {
    let line = text::Text {
        wrapping: text::Wrapping::None,
        bounds: iced_core::Size::new(f32::INFINITY, text.bounds.height),
        ..text
    };
    if P::with_text(line).min_width() <= room {
        return None;
    }
    let content = text.content;
    let start = |cut: usize| content.get(..cut).unwrap_or_default();
    let width = |cut: usize| {
        let candidate = format!("{}{ELLIPSIS}", start(cut));
        P::with_text(text::Text {
            content: candidate.as_str(),
            ..line
        })
        .min_width()
    };
    // Every boundary but the end, where the whole content would stand.
    let cuts: Vec<usize> = content.char_indices().map(|(at, _)| at).collect();
    // The longest start that fits: the widths grow with the start, and the
    // empty start, the first boundary, is taken where none fits.
    let (mut low, mut high) = (0_usize, cuts.len().saturating_sub(1));
    while low < high {
        let middle = low.saturating_add(high.saturating_sub(low).div_ceil(2));
        let fits = cuts.get(middle).is_some_and(|&cut| width(cut) <= room);
        if fits {
            low = middle;
        } else {
            high = middle.saturating_sub(1);
        }
    }
    let kept = match cuts.get(low) {
        Some(&cut) => start(cut),
        None => "",
    };
    Some(format!("{kept}{ELLIPSIS}"))
}

/// A label shaped once and shortened to its room ([`shortened`]), shaped
/// again only where its content, room, font, size or line height change.
#[derive(Debug, Default)]
pub(crate) struct Label<P: text::Paragraph> {
    /// The whole content.
    content: String,
    /// The room it was shortened to.
    room: f32,
    /// What is drawn: the content, or its start and "…".
    shown: paragraph::Plain<P>,
}

impl<P: text::Paragraph> Label<P> {
    /// Brings the label to `text` in `room`; returns whether it changed.
    pub(crate) fn update(&mut self, text: text::Text<&str, P::Font>, room: f32) -> bool {
        let same = self.content == text.content
            && self.room == room
            && self.shown.raw().compare(text.with_content(())) == Difference::None;
        if same {
            return false;
        }
        text.content.clone_into(&mut self.content);
        self.room = room;
        let shown = shortened::<P>(text, room);
        let content = shown.as_deref().unwrap_or(text.content);
        let _ = self.shown.update(text::Text { content, ..text });
        true
    }

    /// The paragraph drawn.
    pub(crate) fn paragraph(&self) -> &P {
        self.shown.raw()
    }

    /// The text drawn.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn shown(&self) -> &str {
        self.shown.content()
    }
}

#[cfg(test)]
mod bar_tests;

#[cfg(test)]
mod tests;
