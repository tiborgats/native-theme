//! [`SegmentedControl`]: one exclusive choice among a row of segments.

use native_theme_egui::convert::u8_from_f32_saturating;
use native_theme_egui::egui::{self, accesskit};
use native_theme_egui::native_theme::{
    Direction, PartStyle, ResolvedTheme as NtResolvedTheme, StyleQuery, WidgetState,
};
use native_theme_egui::{
    NativeThemeUiExt as _, Note, Role, RoleVariant, ThemeAtlas, disabled_label, padding_of,
    text_color_of,
};

use crate::expander::Padding;
use crate::parts::Parts;
use crate::{drawn_box, keys, look, motion, reads, text};

pub(crate) mod boxes;
mod lines;

/// One control of joined segments, one of them selected (`segmented_control`).
///
/// **Boxes of their own.** Where the theme states the space between two segments
/// (`segmented_control.segment_gap`) and the padding of each, as kde-breeze does, each segment is
/// painted as a box of its own, that far from its neighbour, at least as large as its least width
/// and height (`segmented_control.segment(NONE).min_size`, nothing added where unstated); a
/// space below 0 lets two neighbours share a line (the pointer on it is the later one's):
///
/// * Each draws `segmented_control.segment` at its state and its place in the whole control
///   (`GroupPosition`): the fill, the line, the corners and the shadows, its label in
///   `segmented_control.label`'s colour in the middle. The fill and the line change by the
///   part's fades or its `transition`, the label, the shadows and the corners at once.
/// * A hovered, pressed, selected or keyboard-focused one lies above the others, the later of
///   two on top, so its line is whole.
/// * They are as high as the highest, and where `segmented_control.segment_at_least_square`
///   says so at least as wide as high.
/// * `segmented_control.track` is painted round them where it states a fill or a line.
/// * Where the theme states a `segmented_control.separator_width` above 0, a line that wide lies
///   in the middle of the space between two, over those at rest and under the others.
///
/// **Tier C: one frame.** Elsewhere it composes a horizontal row of `egui::Button`s inside a
/// single `egui::Frame` in the `Role::SegmentedControl` scope:
///
/// * The frame carries the scope's resting fill, corner radius and border
///   (`segmented_control.track(NONE)`'s, as the connector maps them), the border
///   stroked inside its edge in whole points, and `segmented_control.track(NONE)`'s
///   padding round the segments on each side the theme states (none elsewhere).
/// * Wherever no segment covers the frame's inside (each `separator_width` gap
///   between two segments of a row, and, wrapped, the gaps between and beside
///   rows), the control paints a line in `segmented_control.separator(NONE).fill`,
///   else in the border's colour: the one thing it paints itself, but for the two
///   lines below. Where the theme states the separator's height
///   (`min_size`) or a fill of it beside a selected, hovered or pressed segment,
///   the gaps show the track and each line is drawn in its own; so it is where the
///   theme states the space between two segments (`segment_gap`), which is then
///   as wide as stated, the line in its middle.
/// * A segment paints no stroke and, at rest, no fill, so a translucent track
///   fill shows once; hovered it lays `segmented_control.segment(HOVER)`'s
///   fill over the track where a rule for `HOVER` states it, and selected the
///   scope's selection fill; pressed, selected or not, `segment(PRESSED)`'s where
///   stated; from one to the other it fades over the segment's
///   `transition`, its label changing at once.
/// * Each segment is rounded by `segmented_control.segment(NONE)`'s corners
///   where stated, else only on the corners it shares with the frame,
///   concentric with it. Where `segmented_control.segment(NONE)` states neither
///   its top nor its bottom padding, the vertical padding is narrowed, never
///   widened, until a one-line segment is the scope's segment height tall.
///
/// **Either way**
///
/// * the line between two segments is asked once, `segmented_control.separator` with the
///   selected, hovered and pressed flags either has, so a rule for one hides it on both sides of
///   that segment; and where `segmented_control.indicator` states a fill and a height for a
///   segment's state, a line of its size lies along the segment's bottom, over its fill. Both
///   change at once with the state;
/// * a segment's fill, line and corners are drawn `segmented_control.segment`'s margin from the
///   place it takes, outside it where the margin is below zero, the chosen one's then over its
///   neighbours'; the place and the label stay;
/// * where the theme's `context.direction` is `Rtl` the first segment lies on the right, and Tab
///   still goes from the first to the last;
/// * the row is a `RadioGroup` for AccessKit and each segment a `RadioButton` and a focus stop,
///   which Space chooses on its release; Enter does nothing to it and passes on. Where the theme
///   states `button.interaction` `GtkButton` both choose it at their press, once while held, and a
///   press of the pointer gives it the focus (gnome-rows.md GN-89.25); where `WinUiButton` both
///   choose it on their release, and the pointer's press gives the focus too (windows.md E144). Where
///   `button.takes_tab` is `false` Tab goes past the segments. The control's
///   `Response` holds them all, marked changed when a click moved the selection.
/// * it has no `.enabled(..)`: under `ui.add_enabled(false, ..)` the track, the dividers, the
///   segments and the labels are drawn as the theme states them for `DISABLED` (and
///   `DISABLED|SELECTED`), and the whole is faded as one widget by
///   `segmented_control.disabled_opacity` over [`Self::backdrop`] (the crate's *Disabled*);
///   with no backdrop and no window background, by egui's own fade. Where the theme states
///   neither a label's colour nor an opacity, the labels take the theme's disabled text, but for
///   a selected one that could hardly be read so on its fill
///   (`native_theme_egui::disabled_label`).
///
/// With no atlas installed, it adds the same buttons in the calling `Ui`'s
/// style, in a row with no frame.
#[must_use = "You should put this widget in a ui with `ui.add(widget);`"]
pub struct SegmentedControl<'a> {
    selected: &'a mut usize,
    segments: Vec<egui::WidgetText>,
    wrap: bool,
    backdrop: Option<egui::Color32>,
}

impl<'a> SegmentedControl<'a> {
    /// A row of `segments`, the one at index `selected` selected; a click sets `selected` to
    /// the index of the segment clicked.
    pub fn new(
        selected: &'a mut usize,
        segments: impl IntoIterator<Item = impl Into<egui::WidgetText>>,
    ) -> Self {
        Self {
            selected,
            segments: segments.into_iter().map(Into::into).collect(),
            wrap: false,
            backdrop: None,
        }
    }

    /// Wraps the segments onto a further line, inside the one outline, where the `Ui` is too
    /// narrow for them (`Ui::horizontal_wrapped`), instead of running past its edge. Where the
    /// theme states `segmented_control.wraps`, that decides instead (kde-breeze: never, K829).
    ///
    /// Segments that are boxes of their own wrap into rows egui's `item_spacing.y` apart, and
    /// each keeps the corners of its place in the whole control: the last one of a row that goes
    /// on is square at its end.
    ///
    /// In one frame a segment rounds the corners it shares with the outline in the rows as placed: the
    /// first row's first and last segments the outline's top corners, the last row's its
    /// bottom ones, where they reach them. egui places the segments one by one, so the rows
    /// are known only after a pass: each pass takes them from the one before, and where they
    /// came out otherwise (the first pass, a changed segment list, a resized `Ui`) it asks egui
    /// to discard the pass and run it again with them known (`Context::request_discard`), and
    /// to repaint, so a pass egui declines to run again is corrected in the next; a pass that
    /// is not shown (an invisible `Ui`, a sizing pass) asks for neither.
    pub fn wrap(mut self) -> Self {
        self.wrap = true;
        self
    }

    /// The colour under the control, which a disabled one is faded over as one widget; the
    /// window's, `colors.window.background`, where not given.
    pub fn backdrop(mut self, backdrop: egui::Color32) -> Self {
        self.backdrop = Some(backdrop);
        self
    }
}

/// The colours a segmented control reads of a theme, every colour read in one place, so the crate's
/// colour-leaf coverage test sees the widget's reads.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Look {
    /// `colors.window.background`: the colour faded over where no backdrop is given; `None`,
    /// egui's own fade of a disabled widget.
    pub(crate) background: Option<egui::Color32>,
    /// `segmented_control.segment(HOVER)`'s fill: what a hovered unselected segment lays over
    /// the group fill, as given; `None`, nothing.
    pub(crate) hover: Option<egui::Color32>,
    /// Whether `segmented_control.segment(NONE)`'s padding states its top or its bottom side:
    /// where it states neither, the segments are fitted to their text.
    pub(crate) padded: bool,
    /// The dividers' colour, `segmented_control.separator(NONE).fill` of a 0.8.0 theme; `None`,
    /// the outline's.
    pub(crate) separator: Option<egui::Color32>,
    /// Whether there are dividers as parts: none where the segments are boxes of their own, each
    /// with a line of its own ([`boxes`]).
    pub(crate) divided: bool,
    /// The space between two segments in one frame, `segmented_control.segment_gap` where
    /// stated, the lines then in its middle ([`lines::between`]); `None`, the
    /// `segmented_control.separator_width` a line fills.
    pub(crate) gap: Option<f32>,
    /// What a disabled control in one frame draws otherwise.
    disabled: DisabledLook,
    /// `segmented_control.track(NONE)`'s padding round the segments, inside the outline, top,
    /// right, bottom, left, each side where stated; none on a side it leaves unstated, as egui's
    /// own row of buttons has none.
    pub(crate) track_padding: Padding,
    /// `segmented_control.segment(NONE).corners` as one radius, every corner of every segment,
    /// where stated; `None`, each segment rounding only the corners it shares with the outline.
    pub(crate) segment_radius: Option<f32>,
}

/// The colours a disabled control in one frame draws where a rule for `DISABLED` states them,
/// each `None`, the enabled one's, where none does.
#[derive(Debug, Clone, Copy, PartialEq)]
struct DisabledLook {
    /// `segmented_control.track(DISABLED)`'s fill and its line's colour.
    track: Option<egui::Color32>,
    line: Option<egui::Color32>,
    /// `segmented_control.separator(DISABLED)`'s fill.
    separator: Option<egui::Color32>,
    /// `segmented_control.segment`'s fill at `DISABLED` and at `DISABLED|SELECTED`.
    segment: Option<egui::Color32>,
    selected: Option<egui::Color32>,
    /// `segmented_control.label`'s colour at the same two.
    label: Option<egui::Color32>,
    selected_label: Option<egui::Color32>,
}

/// The parts of a disabled control in one frame the theme gives a colour of their own, other
/// than the enabled one ([`crate::fade::own_disabled`]): each is drawn in it as stated, and the
/// fade dims the others alone.
#[derive(Debug, Clone, Copy, PartialEq)]
struct OwnDisabled {
    track: bool,
    line: bool,
    separator: bool,
    segment: bool,
    selected: bool,
    label: bool,
    selected_label: bool,
}

impl DisabledLook {
    /// Which of the colours this look holds are the theme `r`'s own for a disabled part.
    fn own(&self, r: &NtResolvedTheme) -> OwnDisabled {
        let sc = &r.segmented_control;
        let off = WidgetState::DISABLED;
        let chosen = off | WidgetState::SELECTED;
        let fill = |part: PartStyle| {
            reads::fill(
                &part,
                "segmented_control.segment(NONE).fill",
                &mut Vec::new(),
            )
        };
        let own = |held: Option<egui::Color32>,
                   state: WidgetState,
                   color: &dyn Fn(WidgetState) -> Option<egui::Color32>| {
            held.is_some() && crate::fade::own_disabled(state, color).is_some()
        };
        let segment = |q| fill(sc.segment(q));
        let label = |q| text_color_of(&sc.label(q));
        OwnDisabled {
            track: own(self.track, off, &|q| fill(sc.track(q))),
            line: own(self.line, off, &|q| reads::stroke_color_of(&sc.track(q))),
            separator: own(self.separator, off, &|q| fill(sc.separator(q))),
            segment: own(self.segment, off, &segment),
            selected: own(self.selected, chosen, &segment),
            label: own(self.label, off, &label),
            selected_label: own(self.selected_label, chosen, &label),
        }
    }

    fn noted(r: &NtResolvedTheme, unmapped: &mut Vec<Note>) -> Self {
        let sc = &r.segmented_control;
        let off = WidgetState::DISABLED;
        let chosen = StyleQuery::new(off | WidgetState::SELECTED).asking(off);
        let (track, separator, segment) = (sc.track(off), sc.separator(off), sc.segment(off));
        Self {
            track: reads::ruled_fill(
                &track,
                &track,
                "segmented_control.track(DISABLED).fill",
                unmapped,
            ),
            line: reads::ruled_stroke(&track, &track),
            separator: reads::ruled_fill(
                &separator,
                &separator,
                "segmented_control.separator(DISABLED).fill",
                unmapped,
            ),
            segment: reads::ruled_fill(
                &segment,
                &segment,
                "segmented_control.segment(DISABLED).fill",
                unmapped,
            ),
            selected: reads::ruled_fill(
                &segment,
                &sc.segment(chosen),
                "segmented_control.segment(DISABLED|SELECTED).fill",
                unmapped,
            ),
            label: reads::state_text_color_of(&sc.label(off)),
            selected_label: reads::ruled_text(&sc.label(off), &sc.label(chosen)),
        }
    }

    /// This look in the scope `ui` over the group's fill `group`: with a label no rule colours,
    /// where nothing dims it, as `native_theme_egui::disabled_label` letters it.
    fn lettered(self, ui: &egui::Ui, r: &NtResolvedTheme, group: egui::Color32) -> Self {
        let alpha = ui.visuals().disabled_alpha();
        if alpha < 1.0 {
            return self;
        }
        let ground = ui.stack().bg_color().blend(self.track.unwrap_or(group));
        let sc = &r.segmented_control;
        let label = |state: WidgetState| {
            let state = state | WidgetState::DISABLED;
            let (segment, label) = (|q| sc.segment(q), |q| sc.label(q));
            text_color_of(&disabled_label(r, state, alpha, ground, segment, label))
        };
        Self {
            label: self.label.or_else(|| label(WidgetState::NONE)),
            selected_label: self.selected_label.or_else(|| label(WidgetState::SELECTED)),
            ..self
        }
    }

    /// Lays the stated colours over `outline` and the scope's resting cell and selection `v`,
    /// which a disabled segment is drawn in ([`fade_as_one`]).
    fn lay(self, outline: &mut Outline, v: &mut egui::Visuals) {
        if let Some(track) = self.track {
            outline.group = track;
        }
        if let Some(line) = self.line {
            outline.stroke.color = line;
        }
        if let Some(separator) = self.separator {
            outline.lines = separator;
        }
        let idle = &mut v.widgets.inactive;
        if let Some(segment) = self.segment {
            idle.weak_bg_fill = segment;
        }
        if let Some(selected) = self.selected {
            v.selection.bg_fill = selected;
        }
        // egui letters both in the override where there is one
        if self.label.is_some() || self.selected_label.is_some() {
            let own = v.override_text_color.take();
            idle.fg_stroke.color = self.label.or(own).unwrap_or(idle.fg_stroke.color);
            let selected = self.selected_label.or(own);
            v.selection.stroke.color = selected.unwrap_or(v.selection.stroke.color);
        }
    }
}

impl Look {
    /// The look of a segmented control of a 0.8.0 theme: the window's background
    /// (`colors.window.background`), the hover layer `segmented_control.segment(HOVER)`'s
    /// fill where a rule for `HOVER` states it (spec §2, `from_state`), whether
    /// `segmented_control.segment(NONE)` states its top or bottom padding, the dividers'
    /// colour, `segmented_control.separator(NONE)`'s fill where stated, the track's padding and
    /// the segments' corners.
    pub(crate) fn of(r: &NtResolvedTheme) -> Self {
        Self::noted(r, &mut Vec::new())
    }

    /// [`Self::of`], with a [`Note::Unmapped`] in `unmapped` at the hover fill's and the
    /// dividers' homes where the theme states one as layers that are all gradients, read as
    /// unstated ([`reads::fill`]), and at the segments' corners' where the theme states them in a
    /// form egui cannot draw as one radius, each segment then rounding only the corners it
    /// shares with the outline ([`reads::corners`]); where the segments are boxes of their own,
    /// at what those do not draw ([`boxes::noted`]).
    pub(crate) fn noted(r: &NtResolvedTheme, unmapped: &mut Vec<Note>) -> Self {
        let sc = &r.segmented_control;
        let hover = sc.segment(WidgetState::HOVER);
        let mut framed = Vec::new();
        let unmapped = if boxes::stated(r) {
            boxes::noted(r, unmapped);
            &mut framed
        } else {
            unmapped
        };
        let [top, _, bottom, _] = padding_of(&sc.segment(WidgetState::NONE));
        Self {
            background: reads::window_background(r),
            hover: reads::ruled_fill(
                &hover,
                &hover,
                "segmented_control.segment(HOVER).fill",
                unmapped,
            ),
            padded: top.is_some() || bottom.is_some(),
            separator: reads::fill(
                &sc.separator(WidgetState::NONE),
                "segmented_control.separator(NONE).fill",
                unmapped,
            ),
            divided: !boxes::stated(r),
            gap: sc.segment_gap.and_then(crate::scope::length),
            disabled: DisabledLook::noted(r, unmapped),
            track_padding: {
                let [top, right, bottom, left] = padding_of(&sc.track(WidgetState::NONE));
                Padding {
                    top,
                    right,
                    bottom,
                    left,
                }
            },
            segment_radius: reads::corners(
                &sc.segment(WidgetState::NONE),
                "segmented_control.segment(NONE).corners",
                unmapped,
            ),
        }
    }
}

impl egui::Widget for SegmentedControl<'_> {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let SegmentedControl {
            selected,
            segments,
            wrap,
            backdrop,
        } = self;
        // Without an atlas, egui's own row.
        let atlas = ThemeAtlas::from_ctx(ui.ctx());
        let resolved = atlas.as_ref().and_then(|atlas| atlas.resolved(ui.ctx()));
        // the theme's rule where it states one (K829: KDE's never wraps), else the application's
        let wrap = resolved
            .and_then(|r| r.segmented_control.wraps)
            .unwrap_or(wrap);
        if let Some(r) = resolved {
            let look = Look::of(r);
            let boxes = boxes::Boxes::of(r, segments.len());
            let unstated = !look.padded;
            let hover = look.hover;
            let separator = look.separator;
            // A disabled calling `Ui`: the opacity its painter had before egui faded it by that
            // `Ui`'s `disabled_alpha`, which the control takes back to fade itself as one by its
            // own `disabled_opacity`, over the backdrop; where neither a backdrop nor the
            // window's background is given, egui's own fade stands.
            let disabled = (!ui.is_enabled())
                .then(|| {
                    let before =
                        crate::fade::outer_fade(ui).map_or(ui.opacity(), |(_, before)| before);
                    let ground = backdrop.or(look.background)?;
                    Some((ground, before))
                })
                .flatten();
            // laid in a wrapping row by the width it takes, as the crate's other scopes
            crate::scope::in_row(ui, crate::scope::Room::Row, |ui| {
                let shown = ui.native_scope(Role::SegmentedControl, RoleVariant::Normal, |ui| {
                    if let Some(boxes) = boxes {
                        let faded = disabled.and_then(|(ground, before)| {
                            let alpha = ui.visuals().disabled_alpha();
                            ui.set_opacity(before);
                            (alpha < 1.0).then_some(crate::fade::Faded::over(ground, alpha))
                        });
                        return boxes::show(
                            ui,
                            (r, &look),
                            &boxes,
                            (selected, segments, wrap),
                            faded,
                        );
                    }
                    let words = r.segmented_control.label(WidgetState::NONE);
                    let (extend, font) = (egui::TextWrapMode::Extend, label_font(ui));
                    let segments: Vec<egui::WidgetText> = segments
                        .into_iter()
                        .map(|label| {
                            text::several(ui, label, Some(&words), Some(extend), font.clone())
                        })
                        .collect();
                    if unstated {
                        fit_height(ui, &segments);
                    }
                    let mut outline = Outline::of(ui);
                    if let Some(separator) = separator {
                        outline.lines = separator;
                    }
                    outline.padding = margin_of(look.track_padding);
                    outline.segment = look
                        .segment_radius
                        .map(|r| egui::CornerRadius::same(u8_from_f32_saturating(r)));
                    lay_over_group(ui.visuals_mut(), hover);
                    keep_resting_margin(ui.visuals_mut());
                    if !ui.is_enabled() {
                        let disabled = look.disabled.lettered(ui, r, outline.group);
                        disabled.lay(&mut outline, ui.visuals_mut());
                    }
                    // the group's own fill, and the fade of what is drawn over it ([`lines`])
                    let group = outline.group;
                    let mut faded = None;
                    if let Some((ground, before)) = disabled {
                        let alpha = ui.visuals().disabled_alpha();
                        if alpha < 1.0 {
                            let own = look.disabled.own(r);
                            fade_as_one(&mut outline, ui.visuals_mut(), (ground, alpha), own);
                            let on_ground = crate::fade::Faded::over(ground, alpha);
                            faded = Some(on_ground.on((group, own.track)));
                        }
                        ui.set_opacity(before);
                    }
                    if let Some(gap) = look.gap {
                        ui.spacing_mut().item_spacing.x = gap;
                    }
                    let rtl = r.context.direction == Direction::Rtl;
                    let contents = |ui: &mut egui::Ui| {
                        let count = segments.len();
                        // an application's own layout from the right lays the row so already
                        let from_right = ui.layout().prefer_right_to_left();
                        let shared = if wrap {
                            // The rows the last pass placed the segments in, kept under the id the
                            // row's response answers with: its `Ui`'s (`egui/src/ui.rs:2203-2215`).
                            Parts::of_id(ui.ctx(), ui.unique_id())
                                .and_then(|parts| segment_rects(&parts, count))
                                .map_or_else(
                                    || by_index(count, rtl || from_right),
                                    |rects| by_place(&rects),
                                )
                        } else {
                            by_index(count, rtl || from_right)
                        };
                        let joined = Joined {
                            outline: &outline,
                            shared: &shared,
                            mirrored: rtl && !from_right,
                        };
                        let framed = outline
                            .frame()
                            .show(ui, |ui| row(ui, selected, segments, Some(joined)));
                        let (changed, rects, states) = framed.inner;
                        // The lines lie where no segment covers the row inside the track's padding.
                        let edge = framed.response.rect.shrink(f32::from(outline.inset()));
                        let p = outline.padding;
                        let inside = egui::Rect::from_min_max(
                            egui::pos2(
                                edge.left() + f32::from(p.left),
                                edge.top() + f32::from(p.top),
                            ),
                            egui::pos2(
                                edge.right() - f32::from(p.right),
                                edge.bottom() - f32::from(p.bottom),
                            ),
                        );
                        let segments: Vec<_> = rects.iter().copied().zip(states).collect();
                        let shown = |color| match faded {
                            Some(faded) => faded.shown((color, false)),
                            None => color,
                        };
                        let painter = ui.painter();
                        if look.gap.is_some() || lines::stated(r) {
                            painter.extend(lines::between(painter, r, &segments, shown));
                        } else {
                            outline.paint_lines(painter, inside, &rects);
                        }
                        for (i, (rect, state)) in segments.into_iter().enumerate() {
                            let segment = (rect, state, boxes::position(i, count));
                            painter.extend(lines::below(painter, r, segment, shown));
                        }
                        // egui's way with a guess that layout proves wrong, as its `Grid` does it:
                        // run the pass again where it is shown (`egui/src/grid.rs:466-468`,
                        // `egui/src/context.rs:1980-1992`), and repaint (`egui/src/grid.rs:290-294`),
                        // so a pass egui does not run again (`Options::max_passes`) is corrected in
                        // the next one.
                        let shown = ui.is_visible() && !ui.is_sizing_pass();
                        if wrap && shown && by_place(&rects) != shared {
                            ui.ctx().request_discard("segmented control wrap");
                            ui.ctx().request_repaint();
                        }
                        (changed, rects)
                    };
                    if wrap {
                        ui.horizontal_wrapped(contents).map_changed(look.divided)
                    } else {
                        ui.horizontal(contents).map_changed(look.divided)
                    }
                });
                let width = shown.response.rect.width();
                (shown.inner, width)
            })
        } else {
            ui.horizontal(|ui| {
                let (changed, rects, _) = row(ui, selected, segments, None);
                (changed, rects)
            })
            .map_changed(true)
        }
    }
}

/// The response of a row whose `inner` says whether a click moved the selection, marked
/// changed when it did, with the row's segments as its `Parts`, and where it is `divided` a
/// divider between each two neighbours in one row.
trait MapChanged {
    fn map_changed(self, divided: bool) -> egui::Response;
}

impl MapChanged for egui::InnerResponse<(bool, Vec<egui::Rect>)> {
    fn map_changed(mut self, divided: bool) -> egui::Response {
        let (changed, segments) = self.inner;
        if changed {
            self.response.mark_changed();
        }
        let mut parts = Parts::default();
        let dividers = if divided {
            dividers(&segments)
        } else {
            Vec::new()
        };
        for (i, segment) in segments.iter().enumerate() {
            parts.push(format!("segment_{i}"), *segment);
            if let Some((_, divider)) = dividers.iter().find(|(after, _)| *after == i) {
                parts.push(format!("divider_{i}"), *divider);
            }
        }
        parts.store(&self.response.ctx, self.response.id);
        self.response
    }
}

/// The dividers between the segments at `segments`, each with the index of the segment it
/// follows: between two segments of one row, side by side and overlapping in height, of one
/// height or two, the gap the row leaves, from the left or from the right. A wrapped row's next
/// segment starts the next row.
fn dividers(segments: &[egui::Rect]) -> Vec<(usize, egui::Rect)> {
    let mut later = segments.iter();
    later.next();
    segments
        .iter()
        .zip(later)
        .enumerate()
        .filter(|(_, (segment, next))| side_by_side(**segment, **next))
        .map(|(i, (segment, next))| {
            let gap = if next.left() >= segment.right() {
                segment.right()..=next.left()
            } else {
                next.right()..=segment.left()
            };
            (i, egui::Rect::from_x_y_ranges(gap, segment.y_range()))
        })
        .collect()
}

/// Whether `a` and `b` lie beside each other in one row: apart across, overlapping in height.
fn side_by_side(a: egui::Rect, b: egui::Rect) -> bool {
    (b.left() >= a.right() || b.right() <= a.left()) && b.top() < a.bottom() && a.top() < b.bottom()
}

/// The joined control, from the segmented control scope's own resting cell: its group fill,
/// `segmented_control.track(NONE)`'s fill, its outline's colour and width, the colour of its
/// dividers and of whatever of the frame's inside no segment covers (the outline's, at rest,
/// where the theme states the dividers no colour of their own), and its corner radius; the
/// track's padding round the segments and the segments' own corners, where the theme states
/// them ([`Look::track_padding`], [`Look::segment_radius`]).
struct Outline {
    group: egui::Color32,
    stroke: egui::Stroke,
    lines: egui::Color32,
    radius: egui::CornerRadius,
    padding: egui::Margin,
    segment: Option<egui::CornerRadius>,
}

impl Outline {
    fn of(ui: &egui::Ui) -> Self {
        let idle = &ui.visuals().widgets.inactive;
        Self {
            group: idle.weak_bg_fill,
            stroke: idle.bg_stroke,
            lines: idle.bg_stroke.color,
            radius: idle.corner_radius,
            padding: egui::Margin::ZERO,
            segment: None,
        }
    }

    /// The outline's width in whole points, the frame's stroke and the row's inset on every
    /// side.
    fn inset(&self) -> u8 {
        u8_from_f32_saturating(self.stroke.width)
    }

    /// The frame round the row: the group fill, inside the outline, the border's colour as
    /// wide as the border in whole points, which the frame strokes inside its rect and lays the
    /// row inside, the track's padding in from it (`egui/src/containers/frame.rs`,
    /// `Frame::paint`, `Frame::widget_rect`), and the border's radius on its corners.
    fn frame(&self) -> egui::Frame {
        egui::Frame::NONE
            .fill(self.group)
            .stroke(egui::Stroke::new(
                f32::from(self.inset()),
                self.stroke.color,
            ))
            .inner_margin(self.padding)
            .corner_radius(self.radius)
    }

    /// The lines, over the group fill, wherever no segment covers the frame's inside, `inside`
    /// ([`uncovered`]): the `separator_width` gap between two neighbouring segments of one row
    /// (`rects`), the gap between two wrapped rows, the room a shorter row or segment leaves; in
    /// the dividers' colour where the theme states one ([`Look::separator`]), else the line
    /// colour the outline is. The one thing the control paints itself: egui's
    /// `Button` has no stroke on one side.
    fn paint_lines(&self, painter: &egui::Painter, inside: egui::Rect, rects: &[egui::Rect]) {
        let inner = self.corners(Shared {
            nw: true,
            ne: true,
            sw: true,
            se: true,
        });
        let pixels_per_point = painter.pixels_per_point();
        for line in uncovered(inside, rects) {
            // a line between two segments is as wide wherever it stands; at a whole scale it is,
            // its two edges rounding alike
            let line = if pixels_per_point.fract() > 0.0 && line.width() < line.height() {
                let whole = native_theme_egui::pixels::whole_rect(line, pixels_per_point);
                egui::Rect::from_x_y_ranges(whole.x_range(), line.y_range())
            } else {
                line
            };
            painter.rect_filled(line, on_corners(line, inside, inner), self.lines);
        }
    }

    /// The corners of a segment: every one the segments' own where the theme states them;
    /// else, on those `shared` with the outline, concentric with it -- the outline's radius less
    /// its width and the larger of the track's two paddings that meet there -- and square where
    /// it meets a divider or the outline's straight edge.
    fn corners(&self, shared: Shared) -> egui::CornerRadius {
        if let Some(segment) = self.segment {
            return segment;
        }
        let inset = u8_from_f32_saturating(self.stroke.width);
        let side = |v: i8| v.max(0).unsigned_abs();
        let p = self.padding;
        let inner = |on: bool, r: u8, a: i8, b: i8| {
            if on {
                r.saturating_sub(inset).saturating_sub(side(a).max(side(b)))
            } else {
                0
            }
        };
        let r = self.radius;
        egui::CornerRadius {
            nw: inner(shared.nw, r.nw, p.top, p.left),
            ne: inner(shared.ne, r.ne, p.top, p.right),
            sw: inner(shared.sw, r.sw, p.bottom, p.left),
            se: inner(shared.se, r.se, p.bottom, p.right),
        }
    }
}

/// Which corners of a segment lie on the outline's corners.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Shared {
    nw: bool,
    ne: bool,
    sw: bool,
    se: bool,
}

/// How far from the outline's corner a segment's corner may lie and still be on it: a point,
/// the plan's ruling (M7-19), for the rounding of egui's layout.
const ON_CORNER: f32 = 1.0;

impl Shared {
    /// The corners of `segment` that lie on a corner of `outline`, within [`ON_CORNER`].
    fn by_place(segment: egui::Rect, outline: egui::Rect) -> Self {
        let on = |a: f32, b: f32| (a - b).abs() <= ON_CORNER;
        let (left, right) = (
            on(segment.left(), outline.left()),
            on(segment.right(), outline.right()),
        );
        let (top, bottom) = (
            on(segment.top(), outline.top()),
            on(segment.bottom(), outline.bottom()),
        );
        Self {
            nw: left && top,
            ne: right && top,
            sw: left && bottom,
            se: right && bottom,
        }
    }
}

/// The shared corners of `count` segments in one row: the first one's left corners and the
/// last one's right, the other way round where they lie `from_right`.
fn by_index(count: usize, from_right: bool) -> Vec<Shared> {
    (0..count)
        .map(|i| {
            let (first, last) = (i == 0, i.saturating_add(1) == count);
            let (left, right) = if from_right {
                (last, first)
            } else {
                (first, last)
            };
            Shared {
                nw: left,
                ne: right,
                sw: left,
                se: right,
            }
        })
        .collect()
}

/// The shared corners of segments placed at `rects`, whose rows the outline holds: the
/// corners on the corners of the rectangle round them all.
fn by_place(rects: &[egui::Rect]) -> Vec<Shared> {
    let outline = rects
        .iter()
        .fold(egui::Rect::NOTHING, |outline, rect| outline.union(*rect));
    rects
        .iter()
        .map(|rect| Shared::by_place(*rect, outline))
        .collect()
}

/// The rectangles of the `count` segments `parts` records, where it records that many.
fn segment_rects(parts: &Parts, count: usize) -> Option<Vec<egui::Rect>> {
    let recorded = parts
        .iter()
        .filter(|(name, _)| name.starts_with("segment_"))
        .count();
    if recorded != count {
        return None;
    }
    (0..count)
        .map(|i| parts.get(&format!("segment_{i}")))
        .collect()
}

/// The track's padding, top, right, bottom, left, as egui's `Margin` holds it: each stated,
/// finite side ([`crate::scope::length`]) in whole points; a side the theme leaves unstated,
/// or states as no finite length, egui's own frame's, `Frame::NONE`'s `Margin::ZERO`.
fn margin_of(
    Padding {
        top,
        right,
        bottom,
        left,
    }: Padding,
) -> egui::Margin {
    let own = egui::Frame::NONE.inner_margin;
    // A length is at least 0 (`scope::length`); the cast saturates at `i8::MAX`, rounded to a
    // whole point as the connector's margins are.
    let side = |v: Option<f32>, own: i8| match v.and_then(crate::scope::length) {
        Some(v) => v.round() as i8,
        None => own,
    };
    egui::Margin {
        left: side(left, own.left),
        right: side(right, own.right),
        top: side(top, own.top),
        bottom: side(bottom, own.bottom),
    }
}

/// The scope's segment colours as what a segment lays over the group fill: an unselected
/// segment paints no fill at rest (`inactive` and `open`, egui's resting cells for a button) and
/// `hover`, `segmented_control.segment(HOVER)`'s fill as given, hovered, and pressed where the
/// theme states no fill for that ([`row`]), nothing where it is `None`; the selected one paints
/// `selection.bg_fill`, the connector's `segmented_control.segment(SELECTED)` fill, which already
/// lies over the group (`egui/src/widget_style.rs:150-155`). The group fill itself is the
/// frame's ([`Outline`]).
fn lay_over_group(v: &mut egui::Visuals, hover: Option<egui::Color32>) {
    let w = &mut v.widgets;
    w.inactive.weak_bg_fill = egui::Color32::TRANSPARENT;
    w.open.weak_bg_fill = egui::Color32::TRANSPARENT;
    let hovered = hover.unwrap_or(egui::Color32::TRANSPARENT);
    w.hovered.weak_bg_fill = hovered;
    w.active.weak_bg_fill = hovered;
}

/// The scope's hovered, pressed and open stroke widths set to the resting one's: egui lays a
/// button out at the inner margin `button_padding + expansion − bg_stroke.width` of its state
/// (`egui/src/theme/default_style.rs:54-71`, `egui/src/containers/frame.rs:313-323`), which a
/// segment keeps while it paints no stroke (`Stroke::NONE`, [`row`]), so a state's stroke wider
/// than the resting one would grow the segment by the difference. The segments paint none of
/// these strokes, so the widths change their size alone.
fn keep_resting_margin(v: &mut egui::Visuals) {
    let w = &mut v.widgets;
    let rest = w.inactive.bg_stroke.width;
    w.hovered.bg_stroke.width = rest;
    w.active.bg_stroke.width = rest;
    w.open.bg_stroke.width = rest;
}

/// A disabled control faded as one widget by `alpha`, the scope's `disabled_alpha`
/// (`segmented_control.disabled_opacity`), over `ground`, as the model defines the opacity, for
/// the entire widget (`docs/platform-facts.md` §2.1.6): each colour composited over what it lies
/// on and faded over `ground` -- the group fill and the outline over `ground`, as the iced
/// connector lays them and `docs/platform-facts.md` §2.25 composites them, the lines and each
/// segment's fill, where it has one, over the group, each label over its segment -- so a part
/// keeps its colour on the part under it and the whole fades. A part of `own` is drawn as
/// stated, and what lies on it fades over it. A disabled segment is in its
/// `inactive` state, as egui hovers no disabled widget (`egui/src/context.rs:1496-1500`).
fn fade_as_one(
    outline: &mut Outline,
    v: &mut egui::Visuals,
    (ground, alpha): (egui::Color32, f32),
    own: OwnDisabled,
) {
    let group = ground.blend(outline.group);
    // the colour the parts on the group fade over, and the parts on a segment
    let base = if own.track { group } else { ground };
    let over = |base, fill: (egui::Color32, bool), own: bool, colour: &mut egui::Color32| {
        if !own {
            *colour = crate::fade::over(base, fill, *colour, alpha);
        }
    };
    over(ground, (ground, false), own.line, &mut outline.stroke.color);
    over(base, (group, false), own.separator, &mut outline.lines);
    over(ground, (ground, false), own.track, &mut outline.group);
    // egui letters both in the override where there is one
    let letters = v.override_text_color.take();
    let idle = &mut v.widgets.inactive;
    idle.fg_stroke.color = letters.unwrap_or(idle.fg_stroke.color);
    v.selection.stroke.color = letters.unwrap_or(v.selection.stroke.color);
    let segment = group.blend(idle.weak_bg_fill);
    if idle.weak_bg_fill != egui::Color32::TRANSPARENT {
        over(base, (group, false), own.segment, &mut idle.weak_bg_fill);
    }
    let on = (segment, own.segment);
    over(base, on, own.label, &mut idle.fg_stroke.color);
    let selected = group.blend(v.selection.bg_fill);
    over(base, (group, false), own.selected, &mut v.selection.bg_fill);
    let on = (selected, own.selected);
    over(base, on, own.selected_label, &mut v.selection.stroke.color);
}

/// The corners of `rect`, a part of `inside`, that lie on `inside`'s own corners, rounded to
/// `inner`, the outline's inner radius, as a segment there rounds them, so nothing of `rect`
/// lies outside the rounded outline; its other corners square.
fn on_corners(
    rect: egui::Rect,
    inside: egui::Rect,
    inner: egui::CornerRadius,
) -> egui::CornerRadius {
    let on = |a: f32, b: f32| (a - b).abs() <= ON_CORNER;
    let (left, right) = (
        on(rect.left(), inside.left()),
        on(rect.right(), inside.right()),
    );
    let (top, bottom) = (
        on(rect.top(), inside.top()),
        on(rect.bottom(), inside.bottom()),
    );
    let at = |here: bool, r: u8| if here { r } else { 0 };
    egui::CornerRadius {
        nw: at(left && top, inner.nw),
        ne: at(right && top, inner.ne),
        sw: at(left && bottom, inner.sw),
        se: at(right && bottom, inner.se),
    }
}

/// What of `inside`, the frame's inside, the segments at `rects` leave uncovered, in rows as
/// they lie (a row's next segment lies beside the one before it, [`side_by_side`]):
/// between two neighbours of a row, the `separator_width` gap, across the row's height; above or
/// below a segment shorter than its row; before a row's first segment and after its last; and
/// between the rows, and above the first and below the last, across `inside`'s width. Empty
/// rectangles are left out. With the segments of one height on one row, it is the dividers.
fn uncovered(inside: egui::Rect, rects: &[egui::Rect]) -> Vec<egui::Rect> {
    let mut rows: Vec<Vec<egui::Rect>> = Vec::new();
    for rect in rects {
        match rows.last_mut() {
            Some(row) if row.last().is_some_and(|last| side_by_side(*last, *rect)) => {
                row.push(*rect);
            }
            _ => rows.push(vec![*rect]),
        }
    }
    for row in &mut rows {
        row.sort_by(|a, b| a.left().total_cmp(&b.left()));
    }
    let mut out = Vec::new();
    let mut push = |x: egui::Rangef, y: egui::Rangef| {
        if x.min < x.max && y.min < y.max {
            out.push(egui::Rect::from_x_y_ranges(x, y));
        }
    };
    let mut top = inside.top();
    for row in &rows {
        let band = row.iter().fold(egui::Rangef::NOTHING, |band, r| {
            egui::Rangef::new(band.min.min(r.top()), band.max.max(r.bottom()))
        });
        push(inside.x_range(), egui::Rangef::new(top, band.min));
        let mut left = inside.left();
        for r in row {
            push(egui::Rangef::new(left, r.left()), band);
            push(r.x_range(), egui::Rangef::new(band.min, r.top()));
            push(r.x_range(), egui::Rangef::new(r.bottom(), band.max));
            left = r.right();
        }
        push(egui::Rangef::new(left, inside.right()), band);
        top = band.max;
    }
    push(inside.x_range(), egui::Rangef::new(top, inside.bottom()));
    out
}

/// The font a button letters a plain label in: the style's `override_font_id`, else its Body
/// font.
fn label_font(ui: &egui::Ui) -> egui::FontId {
    ui.style()
        .override_font_id
        .clone()
        .unwrap_or_else(|| egui::TextStyle::Body.resolve(ui.style()))
}

/// Narrow the scope's vertical button padding until the tallest one-line segment is the
/// scope's `interact_size.y` (`segmented_control.segment(NONE)`'s minimum height) tall; never
/// widen it. Each label is laid out
/// as the button lays it out (`egui/src/atomics/atom_kind.rs:134-135`): unwrapped, in
/// [`label_font`].
fn fit_height(ui: &mut egui::Ui, segments: &[egui::WidgetText]) {
    let font = label_font(ui);
    let text = segments
        .iter()
        .map(|label| {
            label
                .clone()
                .into_galley(
                    ui,
                    Some(egui::TextWrapMode::Extend),
                    f32::INFINITY,
                    font.clone(),
                )
                .size()
                .y
        })
        .fold(0.0, f32::max);
    let fit = (0.5 * (ui.spacing().interact_size.y - text)).max(0.0);
    let padding = &mut ui.spacing_mut().button_padding.y;
    if fit < *padding {
        *padding = fit;
    }
}

/// How a row lies in one frame.
#[derive(Clone, Copy)]
struct Joined<'a> {
    outline: &'a Outline,
    /// The corners each segment shares with the outline, by its index.
    shared: &'a [Shared],
    /// Whether the row is the mirror image of the one its `Ui` lays.
    mirrored: bool,
}

/// `segments`, each laid out as its button lays it out, with its place in the mirror image of
/// the row `ui` lays, wrapped or not, in the same room. The button's size is its text's and the
/// button's frame's (`egui/src/theme/default_style.rs`, `ButtonStyle`) with the stroke of a
/// segment, none.
fn mirrored(
    ui: &mut egui::Ui,
    segments: Vec<egui::WidgetText>,
) -> Vec<(egui::WidgetText, egui::Rect)> {
    let idle = &ui.visuals().widgets.inactive;
    let frame = egui::Frame::NONE
        .inner_margin(ui.spacing().button_padding)
        .apply_stroke_and_expansion_without_layout_shift(idle.bg_stroke, idle.expansion)
        .stroke(egui::Stroke::NONE);
    let margin = frame.total_margin().sum();
    let least = egui::vec2(0.0, ui.spacing().interact_size.y);
    let font = label_font(ui);
    let mut row = egui::Rect::NOTHING;
    let laid: Vec<(egui::WidgetText, egui::Rect)> = segments
        .into_iter()
        .map(|label| {
            let room = ui.available_width() - margin.x;
            let galley = label.into_galley(ui, None, room, font.clone());
            let size = egui::vec2(galley.size().x + margin.x, galley.size().y + margin.y);
            let (_, rect) = ui.allocate_space(size.max(least));
            row = row.union(rect);
            (galley.into(), rect)
        })
        .collect();
    laid.into_iter()
        .map(|(label, rect)| {
            let across = |x: f32| row.left() + row.right() - x;
            let x = across(rect.right())..=across(rect.left());
            (label, egui::Rect::from_x_y_ranges(x, rect.y_range()))
        })
        .collect()
}

/// The segments, laid in `ui`, which is the radio group, as it lays a row; joined inside the
/// outline where one is given, each segment rounding the corners it shares with it. Returns
/// whether a click moved the selection, where each segment lies, and the state each joined one is
/// drawn in.
fn row(
    ui: &mut egui::Ui,
    selected: &mut usize,
    segments: Vec<egui::WidgetText>,
    joined: Option<Joined<'_>>,
) -> (bool, Vec<egui::Rect>, Vec<WidgetState>) {
    let mut changed = false;
    let mut rects = Vec::new();
    let mut states = Vec::new();
    ui.ctx().accesskit_node_builder(ui.unique_id(), |node| {
        node.set_role(accesskit::Role::RadioGroup);
    });
    let segments: Vec<(egui::WidgetText, Option<egui::Rect>)> =
        if joined.is_some_and(|joined| joined.mirrored) {
            let placed = mirrored(ui, segments).into_iter();
            placed.map(|(label, rect)| (label, Some(rect))).collect()
        } else {
            segments.into_iter().map(|label| (label, None)).collect()
        };
    // the chosen segment just laid whose box reaches over the next one, and the place under it
    let mut reaching: Option<(egui::layers::ShapeIdx, egui::Rect)> = None;
    for (i, (label, place)) in segments.into_iter().enumerate() {
        let mut cell = place.map(|place| {
            let layout = egui::Layout::centered_and_justified(egui::Direction::TopDown);
            let salt = ("segment", i);
            let cell = egui::UiBuilder::new().id_salt(salt).max_rect(place);
            ui.new_child(cell.layout(layout))
        });
        let ui = cell.as_mut().unwrap_or(&mut *ui);
        let mut button = egui::Button::new(label).selected(i == *selected);
        if let Some(Joined {
            outline, shared, ..
        }) = joined
        {
            let shared = shared.get(i).copied().unwrap_or_default();
            button = button
                .stroke(egui::Stroke::NONE)
                .corner_radius(outline.corners(shared));
        }
        let response = if joined.is_some() {
            // the theme's keys, and its look of the state: pressed while a pointer or Space
            // holds the segment, not while it only has the focus (egui's `active` entry)
            let id = ui.next_auto_id();
            keys::add(ui, id, keys::Enter::Presses, |ui, press| {
                let last = ui.ctx().read_response(id);
                let kept = ui.visuals().widgets.clone();
                keys::lay(
                    &mut ui.visuals_mut().widgets,
                    last.as_ref(),
                    press,
                    |held| held,
                );
                let mut state = look::pass_state(ui, id);
                if press.held {
                    state |= WidgetState::PRESSED;
                }
                if i == *selected {
                    state |= WidgetState::SELECTED;
                }
                states.push(state);
                let atlas = ThemeAtlas::from_ctx(ui.ctx());
                let mut look = None;
                if let Some(r) = atlas.as_ref().and_then(|atlas| atlas.resolved(ui.ctx())) {
                    button = button.sense(keys::sense(ui, id, keys::passed_by(r)));
                    let part = |state: WidgetState| r.segmented_control.segment(state);
                    let fill = |state: WidgetState| {
                        let pressed = state.contains(WidgetState::PRESSED).then(|| part(state));
                        let pressed = pressed.and_then(|look| {
                            let home = "segmented_control.segment(PRESSED).fill";
                            reads::ruled_fill(&look, &look, home, &mut Vec::new())
                        });
                        let fill = if let Some(pressed) = pressed {
                            pressed
                        } else if state.contains(WidgetState::SELECTED) {
                            ui.visuals().selection.bg_fill
                        } else if state.intersects(WidgetState::HOVER | WidgetState::PRESSED) {
                            kept.hovered.weak_bg_fill
                        } else {
                            kept.inactive.weak_bg_fill
                        };
                        (fill, egui::Stroke::NONE)
                    };
                    let parts = (&part(WidgetState::NONE), &part(state));
                    let ((fill, _), _) = motion::shown(ui.ctx(), (id, None), r, parts, state, fill);
                    button = button.fill(fill);
                    look = Some(part(state));
                }
                let chosen = look.as_ref().filter(|_| i == *selected);
                let own = chosen.and_then(|look| drawn_box::under(ui, look));
                let first = text::next_shape(ui);
                let words = atlas.as_ref().and_then(|atlas| atlas.resolved(ui.ctx()));
                let words = words.map(|r| r.segmented_control.label(state));
                let mut response = text::settled(ui, words.as_ref(), |ui| {
                    text::pens_centred(ui, |ui| ui.add(button))
                });
                if let Some(r) = atlas.as_ref().and_then(|atlas| atlas.resolved(ui.ctx())) {
                    keys::focus_at_press(&response, r);
                    let _ = keys::click_let_go(&mut response, r, false);
                }
                ui.visuals_mut().widgets = kept;
                if let Some(look) = &look {
                    let place = response.rect;
                    let below = reaching.take().filter(|(_, rect)| rect.intersects(place));
                    let below = below.map(|(below, _)| below);
                    drawn_box::lay(ui, (first, below), place, look);
                    reaching = own.map(|own| (own, drawn_box::of(look, place)));
                }
                response
            })
        } else {
            ui.add(button)
        };
        ui.ctx().accesskit_node_builder(response.id, |node| {
            node.set_role(accesskit::Role::RadioButton);
        });
        if response.clicked() && i != *selected {
            *selected = i;
            changed = true;
        }
        rects.push(response.rect);
    }
    (changed, rects, states)
}
