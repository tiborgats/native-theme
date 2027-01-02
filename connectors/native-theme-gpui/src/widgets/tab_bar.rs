//! `TabBar`: a row of tabs on gpui-base's headless `Tabs` and `Tab`, painted
//! from `TabWidget`.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    AnyElement, App, BorderStyle, Bounds, ContentMask, ElementId, Hsla, InteractiveElement as _,
    IntoElement, ParentElement, Pixels, RenderOnce, ScrollHandle, SharedString,
    StatefulInteractiveElement as _, StyleRefinement, Styled, Window, canvas, div, point,
    prelude::FluentBuilder as _, px, quad, rems, size, transparent_black,
};
use gpui_base::{LayoutDirection, LogicalStyledExt as _, Tab as BaseTab, Tabs as BaseTabs};
use gpui_component::StyledExt as _;
use native_theme::TabIndicatorSide;

use super::dim::Dim;
use super::frame::{round_half_toward_zero, round_half_toward_zero_wide, under_pointer};
use super::{Part, PartBounds, ThemeSource, length, outer_edge, over, part_bounds_above};
use crate::{
    FrameLine, Mapped, Unmapped, fill, frame_line, radius, state_fill_of, stated, text_color,
};

/// A tab's side padding where `tab.tab(NONE).padding` states none: gpui-component's for a
/// tab at the default `Size`, 0.75 rem at the theme's font size, the window's rem under
/// gpui-component's `Root` (tab/tab.rs:130-137, `TabVariant::inner_paddings`).
const TAB_PADDING: gpui::Rems = rems(0.75);

/// [`TabLook::padding_left`] and [`TabLook::padding_right`] where the theme
/// states no side padding: gpui-component's for a tab at the default
/// `Size`, as 0.8.2 gave it (its `TAB_PADDING`, 12 px).
const TAB_PADDING_0_8_2: f32 = 12.;

/// What a tab bar paints, from `TabWidget`, the selected tab's shape
/// included: rounded on its top corners and, where the theme states
/// [`outward_radius`](Self::outward_radius), curving out into the bar at its
/// feet.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct TabLook {
    /// `tab.bar(NONE).fill`: the bar behind the tabs.
    pub bar: Hsla,
    /// `tab.tab(NONE).fill`: an unselected tab.
    pub idle: Hsla,
    /// `tab.label(NONE).color`: an unselected tab's label.
    pub idle_text: Hsla,
    /// An unselected tab under the pointer: `tab.tab(HOVER).fill` in place
    /// of its fill, over the bar -- Breeze paints the hover colour at alpha
    /// 0.2 instead of the tab's fill (docs/platform-facts.md §2.11, KDE
    /// `background_color`); the idle fill where the theme states none.
    pub hover: Hsla,
    /// `tab.label(HOVER).color`.
    pub hover_text: Hsla,
    /// `tab.tab(SELECTED).fill`: the selected tab.
    pub active: Hsla,
    /// `tab.label(SELECTED).color`: the selected tab's label.
    pub active_text: Hsla,
    /// `tab.tab(SELECTED).stroke.color`: the selected tab's outline; where
    /// the theme states the sides in colours of their own, that of the round
    /// corners (`border_colors`).
    pub border: Hsla,
    /// The outline's colour on each side, top, right, bottom, left, where the
    /// sides differ in it; `None` where `border` is every side's.
    pub border_colors: Option<[Hsla; 4]>,
    /// `tab.tab(SELECTED).stroke.width`; the widest side's where the theme
    /// states the line on some sides only (`border_sides`).
    pub border_width: Pixels,
    /// The selected tab's outline on each side, top, right, bottom, left,
    /// where the theme states it per side and the sides differ; `None` where
    /// `border_width` is every side's.
    pub border_sides: Option<[Pixels; 4]>,
    /// `tab.tab(SELECTED).corners`, on the selected tab's top corners.
    pub radius: Pixels,
    /// `tab.tab(NONE).min_size[0]`, 0 where unstated, as 0.8.2 gave it; the bar draws
    /// [`min_width_stated`](Self::min_width_stated).
    pub min_width: Pixels,
    /// `tab.tab(NONE).min_size[0]`, `None` where unstated: no least width, as
    /// gpui-component's tab keeps none.
    pub min_width_stated: Option<Pixels>,
    /// `tab.tab(NONE).min_size[1]`.
    pub min_height: Pixels,
    /// `tab.tab(NONE).padding` left, gpui-component's 12px where unstated,
    /// as 0.8.2 gave it; the bar draws
    /// [`padding_left_stated`](Self::padding_left_stated).
    pub padding_left: Pixels,
    /// `tab.tab(NONE).padding` right, gpui-component's 12px where unstated,
    /// as 0.8.2 gave it; the bar draws
    /// [`padding_right_stated`](Self::padding_right_stated).
    pub padding_right: Pixels,
    /// `tab.tab(NONE).padding` left; `None` where unstated, for
    /// gpui-component's 0.75 rem at the window's rem.
    pub padding_left_stated: Option<Pixels>,
    /// `tab.tab(NONE).padding` right; `None` where unstated, for
    /// gpui-component's 0.75 rem at the window's rem.
    pub padding_right_stated: Option<Pixels>,
    /// `tab.tab(NONE).padding` top, where stated.
    pub padding_top: Option<Pixels>,
    /// `tab.tab(NONE).padding` bottom, where stated.
    pub padding_bottom: Option<Pixels>,
    /// `tab.item_gap`: the space between neighbouring tabs; where the theme
    /// states none, gpui-component's for its `TabVariant::Tab`, none
    /// (tab/tab_bar.rs:661-664).
    pub gap: Pixels,
    /// The line that marks the selected tab, where the theme states its
    /// colour, width and side.
    pub indicator: Option<TabIndicator>,
    /// The line along an unselected tab at rest, hovered and pressed:
    /// `tab.indicator` at the tab's own state where it states a fill, as
    /// thick as it states and along `tab.indicator_side` (native-theme
    /// `TabWidget`: every tab whose indicator states a fill for its state
    /// gets the line; adwaita a translucent one on a hovered or pressed
    /// tab, gnome-black-box.md GN-78).
    pub idle_indicator: Option<TabIndicator>,
    /// [`idle_indicator`](Self::idle_indicator) for a hovered tab.
    pub hover_indicator: Option<TabIndicator>,
    /// [`idle_indicator`](Self::idle_indicator) for a pressed tab.
    pub pressed_indicator: Option<TabIndicator>,
    /// `tab.active_outward_corner_radius`: the selected tab's outward bottom
    /// corners, where the theme states a positive one. The selected tab's
    /// outline then has no bottom edge, and at each of its feet a flare
    /// spreads its fill into the bar's bottom edge, the outline running on
    /// down the curve, as WinUI 3's `TabView` draws its selected tab
    /// (docs/platform-facts.md §2.11, `active_outward_corner_radius`;
    /// [`TabBar`]).
    pub outward_radius: Option<Pixels>,
    /// `tab.tab(SELECTED).stroke_inset`: how far inside the selected tab's
    /// outer edge its outline's centre lies; `None`: half the line.
    pub stroke_inset: Option<Pixels>,
    /// `layout.raster_rule`: where it is Qt's, the selected tab below
    /// scale 1 is laid as Breeze's Qt lays it ([`TabBar`]).
    pub raster_rule: Option<native_theme::RasterRule>,
}

/// One quad of the selected tab's flares ([`flare_quads`]): an annulus,
/// drawn as a transparent quad's border, clipped to the flare's square.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct FlareQuad {
    /// The flare's square, the quad's content mask.
    pub(crate) clip: Bounds<Pixels>,
    /// The annulus's outer bounds, about the curve's centre.
    pub(crate) bounds: Bounds<Pixels>,
    /// The annulus's outer radius, the quad's corner radius.
    pub(crate) radius: Pixels,
    /// The annulus's width, the quad's border.
    pub(crate) width: Pixels,
    /// The annulus's colour.
    pub(crate) color: Hsla,
}

/// The quads of the two flares at the feet of the selected tab whose outer
/// bounds are `tab`, outline included; none where `look` has no
/// [`outward_radius`](TabLook::outward_radius).
///
/// With `r` that radius and `w` the outline's width, each flare lies in an
/// `r` by `r` square at the tab's bottom, set `w` in from its outer edge, as
/// WinUI's outline lies just outside its fill (docs/platform-facts.md
/// §2.11): the left one's right edge at `x0 + w`, the right one's left edge
/// at `x1 - w`. About the square's upper outer corner, clipped to the
/// square, an annulus from `r - w` (or 0) out to `r * sqrt(2) + 1`, past the
/// square's far corner, in `tab.tab(SELECTED).fill`, and, where `w` is
/// positive, one from `r - w` (or 0) to `r` in `tab.tab(SELECTED).stroke.color`, the
/// outline continued down the curve on the disc's side to the bar's bottom
/// edge. The outline is painted after the fill and over it, so what shows is
/// the square less the quarter disc of radius `r` in the fill and the band
/// in the outline. The fill reaches under the band, not only to `r`, because
/// gpui snaps each quad's bounds and border width to device pixels and only scales its corner
/// radius (gpui `src/window.rs:5493-5506`); GPUI Fast clamps a radius that fits the quad to the
/// snapped size without rounding it (gpui-fast `src/window.rs:4127-4144`, called at `:5655`):
/// two annuli that only met at `r` would part along the curve at a fractional scale, while the
/// overlap stays closed at any. At the square's top the band covers the side edge's own column,
/// so the two are one line; below it, the fill covers the side edge's foot. Each square is the
/// quads' content mask, which gpui widens to whole device pixels (gpui `src/window.rs:4044-4073`,
/// `cover_bounds`; gpui-fast `src/window.rs:4150-4180`). The fills
/// come first, then the outlines.
pub(crate) fn flare_quads(tab: Bounds<Pixels>, look: &TabLook) -> Vec<FlareQuad> {
    let Some(r) = look.outward_radius else {
        return Vec::new();
    };
    let r = f32::from(r);
    let w = f32::from(look.border_width);
    let (left, right) = (f32::from(tab.left()), f32::from(tab.right()));
    let top = f32::from(tab.bottom()) - r;
    let far = r * std::f32::consts::SQRT_2 + 1.0;
    // Each foot's square's left edge and its curve's centre.
    let feet = [(left + w - r, left + w - r), (right - w, right - w + r)];
    let ring = |(edge, centre): (f32, f32), outer: f32, width: f32, color: Hsla| FlareQuad {
        clip: Bounds::new(point(px(edge), px(top)), size(px(r), px(r))),
        bounds: Bounds::new(
            point(px(centre - outer), px(top - outer)),
            size(px(outer + outer), px(outer + outer)),
        ),
        radius: px(outer),
        width: px(width),
        color,
    };
    // The outline's inner radius, where the fill begins too.
    let inner = (r - w).max(0.0);
    let fills = feet.map(|foot| ring(foot, far, far - inner, look.active));
    let outlines = (w > 0.0).then(|| feet.map(|foot| ring(foot, r, r - inner, look.border)));
    fills
        .into_iter()
        .chain(outlines.into_iter().flatten())
        .collect()
}

/// An absolute, empty canvas that paints the selected tab's flares
/// ([`flare_quads`]) about the outer bounds `tab` holds once the frame has
/// laid the tab out, each quad under the content mask of its square, which
/// gpui intersects with the row's own clip.
fn flares(tab: Rc<Cell<Option<Bounds<Pixels>>>>, look: TabLook) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |_, (), window, _| {
            let Some(tab) = tab.get() else {
                return;
            };
            for flare in flare_quads(tab, &look) {
                window.with_content_mask(Some(ContentMask { bounds: flare.clip }), |window| {
                    window.paint_quad(quad(
                        flare.bounds,
                        flare.radius,
                        transparent_black(),
                        flare.width,
                        flare.color,
                        BorderStyle::default(),
                    ));
                });
            }
        },
    )
    .absolute()
}

/// The line along one edge of the selected tab: `tab.indicator(SELECTED).fill`,
/// `tab.indicator(SELECTED).min_size[1]` thick, along `tab.indicator_side`
/// (docs/platform-facts.md §2.11: Breeze's `Highlight` strip on top,
/// libadwaita's accent and Material's `primary` at the bottom).
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct TabIndicator {
    /// `tab.indicator(SELECTED).fill`.
    pub color: Hsla,
    /// `tab.indicator(SELECTED).min_size[1]`: the line's thickness.
    pub width: Pixels,
    /// `tab.indicator_side`.
    pub side: TabIndicatorSide,
}

/// The space between tabs where `tab.item_gap` is unstated: gpui-component
/// lays the tabs of its default variant, `TabVariant::Tab`, with no gap
/// (tab/tab_bar.rs:661-664).
const TAB_GAP: f32 = 0.;

/// A stated side, `None` where it is unstated, or `Err` where it is not a
/// finite, non-negative length.
fn side(v: Option<f32>) -> Result<Option<Pixels>, ()> {
    v.map_or(Ok(None), |v| length(v).map(Some).ok_or(()))
}

impl TabLook {
    /// The look of a tab bar of a 0.8.0 theme, each field read at its home:
    /// the bar's `tab.bar(NONE)` fill; an unselected tab's `tab.tab(NONE)`
    /// fill, minimum size and padding and its `tab.label(NONE)` colour; a
    /// hovered one's fill where a rule states it for `HOVER`, and its label's
    /// colour (the selected tab's where unruled); the selected tab's `tab.tab(SELECTED)` fill, its stroke where
    /// stated (no outline where not), its corners where stated (gpui-component's
    /// square ones where not) and its label's colour; the selected tab's
    /// indicator, `tab.indicator(SELECTED)`, its fill where stated and its
    /// minimum height, an exact thickness being stated as its minimum and
    /// maximum; an unselected tab's, at rest, hovered and pressed, where
    /// `tab.indicator` states a fill for that state; and `tab.item_gap`, `tab.indicator_side` and
    /// `tab.active_outward_corner_radius`.
    ///
    /// # Errors
    ///
    /// [`Unmapped`] where the theme leaves one of the
    /// others unstated, states one in a form gpui cannot draw, or gives a
    /// length that is not finite.
    pub fn of(r: &native_theme::ResolvedTheme) -> Mapped<Self> {
        Self::at(r, native_theme::WidgetState::NONE)
    }

    /// [`TabLook::of`] with `state` added to every part's own: none, or
    /// `DISABLED` for a disabled bar, whose parts are dimmed by [`Dim`].
    pub(crate) fn at(
        r: &native_theme::ResolvedTheme,
        state: native_theme::WidgetState,
    ) -> Mapped<Self> {
        use native_theme::{PartStated, WidgetState};
        let t = &r.tab;
        let chosen = state | WidgetState::SELECTED;
        let hovered = under_pointer(state, focus_stays_on_selected(r));
        let dim = Dim::of(r);
        let tab_at = |at| dim.part(at, |s| t.tab(s));
        let line_at = |at| dim.part(at, |s| t.indicator(s));
        let label_at = |at| tab_label(r, at);
        let tab = tab_at(state);
        let selected = tab_at(chosen);
        let line = line_at(chosen);
        let state_line = |at: WidgetState, home: &'static str| {
            let line = line_at(at);
            line.stated
                .contains(PartStated::FILL)
                .then(|| fill(&line, home).map(|colour| (colour, line.min_size[1])))
                .transpose()
        };
        let state_lines = [
            state_line(state, "tab.indicator(NONE).fill")?,
            state_line(hovered, "tab.indicator(HOVER).fill")?,
            state_line(
                hovered | WidgetState::PRESSED,
                "tab.indicator(HOVER | PRESSED).fill",
            )?,
        ];
        let curves_out = t.active_outward_corner_radius.is_some_and(|r| r > 0.);
        let outline = selected_outline(&selected, curves_out)?;
        super::finite(
            Self::from_reads(&TabReads {
                bar: fill(&dim.part(state, |s| t.bar(s)), "tab.bar(NONE).fill")?,
                idle: fill(&tab, "tab.tab(NONE).fill")?,
                idle_text: text_color(&label_at(state), "tab.label(NONE).color")?,
                hover: state_fill_of(&tab_at(hovered), "tab.tab(HOVER).fill")?,
                hover_text: if hovered == state {
                    text_color(&label_at(state), "tab.label(NONE).color")?
                } else {
                    hover_label(label_at, state, "tab.label(HOVER).color")?
                },
                active: fill(&selected, "tab.tab(SELECTED).fill")?,
                active_text: text_color(&label_at(chosen), "tab.label(SELECTED).color")?,
                outline,
                radius: if selected.stated.contains(PartStated::CORNERS) {
                    top_radius(&selected, "tab.tab(SELECTED).corners")?
                } else {
                    TAB_RADIUS
                },
                min_width: tab.min_size[0],
                min_height: stated(tab.min_size[1], "tab.tab(NONE).min_size[1]")?,
                padding: crate::padding_of(&tab),
                item_gap: t.item_gap,
                indicator_color: line
                    .stated
                    .contains(PartStated::FILL)
                    .then(|| fill(&line, "tab.indicator(SELECTED).fill"))
                    .transpose()?,
                indicator_width: line.min_size[1],
                indicator_side: t.indicator_side,
                state_lines,
                outward_radius: t.active_outward_corner_radius,
                stroke_inset: selected.stroke_inset,
                raster_rule: r.layout.raster_rule,
            }),
            "tab.tab(NONE)",
        )
    }

    fn from_reads(t: &TabReads) -> Option<Self> {
        let line_of = |line: Option<(Hsla, Option<f32>)>| -> Option<Option<TabIndicator>> {
            let Some((color, width)) = line else {
                return Some(None);
            };
            Some(match (side(width).ok()?, t.indicator_side) {
                (Some(width), Some(on)) => Some(TabIndicator {
                    color,
                    width,
                    side: on,
                }),
                _ => None,
            })
        };
        let [idle_line, hover_line, pressed_line] = t.state_lines;
        let [top, right, bottom, left] = t.padding;
        let (border_width, border_sides) = super::line_widths(t.outline.widths)?;
        let (left, right) = (side(left).ok()?, side(right).ok()?);
        Some(Self {
            bar: t.bar,
            idle: t.idle,
            idle_text: t.idle_text,
            hover: t.hover.map_or(t.idle, |hover| over(t.bar, hover)),
            hover_text: t.hover_text,
            active: t.active,
            active_text: t.active_text,
            border: t.outline.color,
            border_colors: t.outline.colors,
            border_width,
            border_sides,
            radius: length(t.radius)?,
            min_width: side(t.min_width).ok()?.unwrap_or_default(),
            min_width_stated: side(t.min_width).ok()?,
            min_height: length(t.min_height)?,
            padding_left: left.unwrap_or(px(TAB_PADDING_0_8_2)),
            padding_right: right.unwrap_or(px(TAB_PADDING_0_8_2)),
            padding_left_stated: left,
            padding_right_stated: right,
            padding_top: side(top).ok()?,
            padding_bottom: side(bottom).ok()?,
            gap: side(t.item_gap).ok()?.unwrap_or(px(TAB_GAP)),
            indicator: match (
                t.indicator_color,
                side(t.indicator_width).ok()?,
                t.indicator_side,
            ) {
                (Some(color), Some(width), Some(side)) => Some(TabIndicator { color, width, side }),
                _ => None,
            },
            idle_indicator: line_of(idle_line)?,
            hover_indicator: line_of(hover_line)?,
            pressed_indicator: line_of(pressed_line)?,
            outward_radius: side(t.outward_radius).ok()?.filter(|r| *r > px(0.)),
            stroke_inset: side(t.stroke_inset).ok()?,
            raster_rule: t.raster_rule,
        })
    }

    /// The fields of the focus ring [`TabBar`] draws round a tab, `part` the
    /// tab at its focused state, that it draws other than a 0.8.0 theme `r`
    /// states, at their homes: the tab's own ring where the theme states one
    /// (`tab.tab(FOCUSED).focus`), else the global one
    /// ([`part_focus`](super::part_focus)). The ring is a band over the
    /// tab's fills, against the tab's edge and inside it, in the ring's
    /// stated `corners` where it states them, else in the tab's own. An
    /// `offset`, or an `offset_sides`, other than minus the stroke's width, the one that puts the
    /// stroke's band against the edge inside the tab (0.8.0 spec §2,
    /// `FocusIndicator`), is not drawn: the tabs' row scrolls sideways and
    /// clips its tabs, so a band placed outside a tab would lose its part
    /// left of the first tab and right of the last (gpui's
    /// `Style::overflow_mask`). An indicator the tab
    /// cannot draw at all is named at its home: a fill, a ring's stroke
    /// stated per side, concentric corners. An underline (kde-breeze's,
    /// kde-more.md K164) is drawn under the focused tab's label, and only a
    /// stroke stated per side is named. Empty where the indicator is drawn as
    /// stated, or none is drawn.
    #[must_use]
    pub fn ring_unmapped(
        r: &native_theme::ResolvedTheme,
        part: &native_theme::PartStyle,
    ) -> Vec<Unmapped> {
        let Some((f, homes)) = super::part_focus(r, part, super::RingHomes::TAB) else {
            return Vec::new();
        };
        if f.kind == native_theme::FocusKind::Underline {
            return match f.stroke {
                native_theme::Stroke::None | native_theme::Stroke::Uniform { .. } => Vec::new(),
                _ => vec![Unmapped(homes.stroke)],
            };
        }
        let ring = match super::FocusRing::indicator(f, &homes) {
            Ok(Some(ring)) => ring,
            Ok(None) => return Vec::new(),
            Err(unmapped) => return vec![unmapped],
        };
        if [ring.offset, ring.sides] == [-ring.width; 2] {
            Vec::new()
        } else {
            vec![Unmapped(homes.offset)]
        }
    }
}

/// The selected tab's corner radius where a 0.8.0 theme states none:
/// gpui-component's square corners for its default variant, `TabVariant::Tab`
/// (gpui-component 0.10.0 tab/tab.rs:410-419, `TabVariant::radius`).
const TAB_RADIUS: f32 = 0.;

/// The radius of a selected tab's two upper corners, the ones the bar rounds:
/// one radius for every corner, or the two upper ones alike over two square
/// lower ones, a tab open to its page (kde-breeze's, kde-more.md K249);
/// [`Unmapped`] at `home` for any other corners.
fn top_radius(part: &native_theme::PartStyle, home: &'static str) -> Mapped<f32> {
    use native_theme::CornerRadius;
    match part.corners.radius {
        CornerRadius::PerCorner {
            top_left,
            top_right,
            bottom_right,
            bottom_left,
        } if top_left == top_right && bottom_right == 0.0 && bottom_left == 0.0 => Ok(top_left),
        _ => radius(part, home),
    }
}

/// The selected tab's outline, as its colour and width on each side, top,
/// right, bottom, left: the stroke of `tab.tab(SELECTED)` as
/// [`crate::frame_line`] reads it; none where the theme states no stroke or
/// states that it has none, a width of 0 and a colour no border of no width
/// paints, transparent. A tab that `curves_out` at its feet is drawn in one
/// colour with its flares ([`flare_quads`]), so sides in colours of their own
/// are not mapped there.
fn selected_outline(part: &native_theme::PartStyle, curves_out: bool) -> Mapped<FrameLine> {
    use native_theme::{PartStated, Stroke};
    const HOME: &str = "tab.tab(SELECTED).stroke.color";
    if !part.stated.contains(PartStated::STROKE) || matches!(part.stroke.prevailing(), Stroke::None)
    {
        return Ok(FrameLine {
            color: transparent_black(),
            widths: [0.; 4],
            colors: None,
        });
    }
    let line = frame_line(part, HOME)?;
    if curves_out && line.colors.is_some() {
        let (color, widths) = crate::control_line(part, HOME)?;
        return Ok(FrameLine {
            color,
            widths,
            colors: None,
        });
    }
    Ok(line)
}

/// A hovered tab's label colour, its label `label` at a state, its home `home`: where a
/// rule states it for `HOVER`, that one; else gpui-component's own hovered
/// label, `tab_active_foreground` (gpui-component 0.10.0 tab/tab.rs:219-222,
/// `TabVariant::hovered`), which the connector colours from the selected
/// tab's label, `tab.label(SELECTED).color` (0.8.0 spec §10, rule 0). `state`
/// is added to both.
fn hover_label(
    label: impl Fn(native_theme::WidgetState) -> native_theme::TextStyle,
    state: native_theme::WidgetState,
    home: &'static str,
) -> Mapped<Hsla> {
    use native_theme::WidgetState;
    match crate::state_text_color(&label(state | WidgetState::HOVER), home)? {
        Some(hover) => Ok(hover),
        None => text_color(
            &label(state | WidgetState::SELECTED),
            "tab.label(SELECTED).color",
        ),
    }
}

/// `tab.label` at `state`, as a disabled bar's tab is dimmed ([`Dim::on`]).
fn tab_label(
    r: &native_theme::ResolvedTheme,
    state: native_theme::WidgetState,
) -> native_theme::TextStyle {
    let t = &r.tab;
    let dim = Dim::of(r);
    let bar = dim.part(state & native_theme::WidgetState::DISABLED, |s| t.bar(s));
    let bar = super::dim::ground_of(r, [bar]);
    let dim = dim.on(state, bar, |s| t.tab(s));
    dim.text(state, |s| t.label(s))
}

/// The selected tab's fill and the line all round it at `chosen`, its state
/// with `SELECTED`, `radius` round on top, the fill ending under the line as
/// the stroke's alignment says; `None` where a
/// [`PartFrame`](super::PartFrame) cannot draw them.
fn selected_frame(
    r: &native_theme::ResolvedTheme,
    chosen: native_theme::WidgetState,
    radius: Pixels,
) -> Option<super::PartFrame> {
    use native_theme::{CornerRadius, Corners, PartStated};
    let mut part = Dim::of(r).part(chosen, |s| r.tab.tab(s));
    part.corners = Corners {
        radius: CornerRadius::PerCorner {
            top_left: f32::from(radius),
            top_right: f32::from(radius),
            bottom_right: 0.0,
            bottom_left: 0.0,
        },
        ..Corners::NONE
    };
    part.stated |= PartStated::CORNERS;
    super::PartFrame::new(&part, "tab.tab(SELECTED)").ok()
}

/// Whether the selected tab is laid as Breeze's Qt lays it below scale 1
/// ([`qt_selected_tab`]): where the theme paints by Qt's raster engine
/// (`layout.raster_rule` `RasterRule::QtRaster`, whose thin drawer this
/// is), below 1, a line on its left, right and top side and none on its
/// bottom (kde-more.md K249), over a bar of an opaque fill.
pub(super) fn laid_as_qt(look: &TabLook, scale: f32) -> bool {
    look.raster_rule == Some(native_theme::RasterRule::QtRaster)
        && scale < 1.0
        && look.bar.a >= 1.0
        && look.border_sides.is_some_and(|[top, right, bottom, left]| {
            bottom == px(0.) && [top, right, left].iter().all(|w| *w == look.border_width)
        })
}

/// The selected tab's fill where it ends under its line: at the line's
/// centre line where the stroke is `Center` (kde-breeze's pen, K440), at its
/// inner edge where it is `Outside` (`super::frame::paint_fill_under`), on
/// the sides that draw one, none at the bottom of a tab that `curves_out`.
/// A translucent line shows it, and the rim of a round corner
/// (native-theme `StrokeAlign`). `None` under a line `Inside` and under an
/// opaque one of the fill's colour, as in a [`PartFrame`](super::PartFrame):
/// the outline's own box fills the whole tab.
fn fill_under_line(
    r: &native_theme::ResolvedTheme,
    chosen: native_theme::WidgetState,
    look: &TabLook,
    curves_out: bool,
) -> Option<gpui::AnyElement> {
    use native_theme::StrokeAlign;
    let align = super::frame::align_of(&Dim::of(r).part(chosen, |s| r.tab.tab(s)).stroke);
    let ends = matches!(align, StrokeAlign::Center | StrokeAlign::Outside);
    if !ends || (look.border == look.active && look.border.a >= 1.0) {
        return None;
    }
    let [top, right, bottom, left] = look
        .border_sides
        .unwrap_or([look.border_width; 4])
        .map(f32::from);
    let bottom = if curves_out { 0.0 } else { bottom };
    let radius = f32::from(look.radius);
    let fill = look.active;
    let painted = canvas(
        |_, _, _| {},
        move |bounds, (), window, _| {
            super::frame::paint_fill_under(
                bounds,
                fill,
                [radius, radius, 0.0, 0.0],
                [top, right, bottom, left],
                align,
                window,
            )
        },
    );
    Some(painted.size_full().into_any_element())
}

/// The colour of the outline down the selected tab's flares, which lies over
/// their fill ([`flare_quads`]): the stated one, and where the line lies
/// outside the fill (`StrokeAlign::Outside`) and lets what is under it show,
/// that on the bar, which is what lies there, as beside the tab's sides
/// ([`fill_under_line`]).
fn flare_line(
    r: &native_theme::ResolvedTheme,
    chosen: native_theme::WidgetState,
    look: &TabLook,
) -> Hsla {
    let align = super::frame::align_of(&Dim::of(r).part(chosen, |s| r.tab.tab(s)).stroke);
    if align == native_theme::StrokeAlign::Outside && look.border.a < 1.0 && look.bar.a >= 1.0 {
        over(look.bar, look.border)
    } else {
        look.border
    }
}

/// The 8-bit colour `c` is drawn in, as the theme stated it.
fn qt_colour(c: Hsla) -> native_theme::Color {
    let rgba: gpui::Rgba = c.into();
    let byte = |v: f32| f32::from(crate::colors::channel_byte(v)) / 255.0;
    native_theme::Color {
        r: byte(rgba.r),
        g: byte(rgba.g),
        b: byte(rgba.b),
        a: byte(rgba.a),
    }
}

/// The quads, each one device row's run of opaque pixels, of the selected
/// tab whose outer bounds are `tab`, as Breeze's Qt paints its current tab
/// below scale 1 (probe G1, K440): one antialiased rounded path, its top
/// corners `radius` less the line's inset round, its bottom ones square,
/// the inset `look.stroke_inset` (half the line `look.border_width` where
/// the theme states none) inside the tab's sides and top, its foot at the
/// tab's height + s² + 1 less the inset, below the bar; the brush
/// `look.active` filled by its area over the bar's `look.bar`, to the line's
/// centre, then the line in `look.border` by Qt's thin line drawer (the
/// pen's passes, the path run anticlockwise from its top side's left end),
/// all cut to `clip`, the device pixels of the bar the tab lies in (`device`
/// the window's). `None` where the line is no thin pen at `scale` or a
/// colour cannot be laid.
fn qt_selected_tab(
    tab: Bounds<Pixels>,
    look: &TabLook,
    scale: f32,
    device: native_theme::DevicePixels,
    clip: native_theme::DevicePixels,
) -> Option<Vec<(Bounds<Pixels>, Hsla)>> {
    use native_theme::{QtBoxPath, QtFillRule, QtPath, QtPenJoin, QtPenLaid};
    let s = f64::from(scale);
    let f = |v: Pixels| f64::from(f32::from(v));
    let line = f(look.border_width);
    let inset = look.stroke_inset.map_or(line / 2.0, f);
    let round = (f(look.radius) - inset).max(0.0);
    let foot = f(tab.size.height) + s * s + 1.0 - inset;
    let path = QtPath::rounded_box(
        [
            f(tab.left()) + inset,
            f(tab.top()) + inset,
            f(tab.size.width) - inset - inset,
            foot - inset,
        ],
        [[round; 2], [round; 2], [0.0; 2], [0.0; 2]],
        QtBoxPath::TopAnticlockwise,
    )?;
    let QtPenLaid::Thin(pen) = native_theme::qt_pen_path(
        &path,
        s,
        [0.0, 0.0],
        line,
        QtPenJoin::default(),
        device,
        clip,
    )?
    else {
        return None;
    };
    let brush = native_theme::qt_fill_path(&path, QtFillRule::OddEven, s, [0.0, 0.0], clip)?;
    let ground = {
        let c = qt_colour(look.bar);
        [c.r, c.g, c.b].map(crate::colors::channel_byte)
    };
    let fill = native_theme::qt_raster_source8(qt_colour(look.active), 1.0)?;
    let ink = native_theme::qt_raster_source8(qt_colour(look.border), 1.0)?;
    let device_at = |v: Pixels| (f(v) * s).round() as i64;
    let rows = device_at(tab.top()).saturating_sub(1).max(clip.top)..=clip.bottom;
    let columns = device_at(tab.left()).saturating_sub(1).max(clip.left)
        ..=device_at(tab.right()).saturating_add(1).min(clip.right);
    let to_hsla = |[r, g, b]: [u8; 3]| -> Hsla {
        gpui::Rgba {
            r: f32::from(r) / 255.0,
            g: f32::from(g) / 255.0,
            b: f32::from(b) / 255.0,
            a: 1.0,
        }
        .into()
    };
    let pixel = |x: i64, y: i64| -> Option<Option<[u8; 3]>> {
        let passes = pen.at(x, y);
        let filled = match brush.at(x, y) {
            Some(cover) if cover > 0 => native_theme::qt_raster_composite(ground, fill, &[cover])?,
            _ if passes.is_empty() => return Some(None),
            _ => ground,
        };
        native_theme::qt_raster_composite(filled, ink, passes).map(Some)
    };
    let quad_of = |y: i64, from: i64, to: i64, colour: [u8; 3]| {
        let at = |v: i64| px((v as f64 / s) as f32);
        (
            Bounds::from_corners(
                point(at(from), at(y)),
                point(at(to), at(y.saturating_add(1))),
            ),
            to_hsla(colour),
        )
    };
    let mut quads = Vec::new();
    for y in rows {
        let mut run: Option<(i64, [u8; 3])> = None;
        for x in columns.clone() {
            let laid = pixel(x, y)?;
            match (run, laid) {
                (Some((_, colour)), Some(now)) if colour == now => {}
                (Some((from, colour)), _) => {
                    quads.push(quad_of(y, from, x, colour));
                    run = laid.map(|now| (x, now));
                }
                (None, _) => run = laid.map(|now| (x, now)),
            }
        }
        if let Some((from, colour)) = run {
            quads.push(quad_of(y, from, columns.end().saturating_add(1), colour));
        }
    }
    Some(quads)
}

/// Paints the selected tab whose outer bounds are `tab` as Breeze's Qt
/// does below scale 1 ([`qt_selected_tab`]), cut to the bar's device
/// pixels, the content mask it is painted under, and in a bar that wraps
/// (`wrapped`), which lays no mask, to the tab's own row; where it cannot,
/// as a quad of `look.active` with `look.border` on its sides and top.
/// Where the tab's height `stated` is stated, the path's foot follows it, as
/// Qt's tab rect does, not the height gpui lays it on, rhz(H × s) device
/// pixels (round half toward zero, [`bottom_margin`]): where H × s is no
/// whole number the bar ends inside a device row, and the path is laid
/// H − rhz(H × s) / s taller (probe G1, K440: 13.5 pt at 0.4, 14 pt at 0.3).
fn paint_qt_selected_tab(
    tab: Bounds<Pixels>,
    stated: Option<Pixels>,
    look: &TabLook,
    wrapped: bool,
    window: &mut Window,
) {
    let scale = window.scale_factor();
    let path_tab = match stated.filter(|_| scale > 0.0) {
        Some(stated) => {
            let (h, s) = (f64::from(f32::from(stated)), f64::from(scale));
            let laid = round_half_toward_zero_wide(h * s) / s;
            let height = f64::from(f32::from(tab.size.height)) + h - laid;
            Bounds {
                origin: tab.origin,
                size: gpui::size(tab.size.width, px(height as f32)),
            }
        }
        None => tab,
    };
    let device_at = |v: Pixels| (f64::from(f32::from(v)) * f64::from(scale)).round() as i64;
    let mask = window.content_mask().bounds;
    let (top, bottom) = if wrapped {
        (mask.top().max(tab.top()), mask.bottom().min(tab.bottom()))
    } else {
        (mask.top(), mask.bottom())
    };
    let viewport = window.viewport_size();
    let clip = native_theme::DevicePixels::new(
        device_at(mask.left()),
        device_at(top),
        device_at(mask.right()).saturating_sub(1),
        device_at(bottom).saturating_sub(1),
    );
    let device = native_theme::DevicePixels::new(
        0,
        0,
        device_at(viewport.width).saturating_sub(1),
        device_at(viewport.height).saturating_sub(1),
    );
    match qt_selected_tab(path_tab, look, scale, device, clip) {
        Some(quads) => {
            for (bounds, colour) in quads {
                window.paint_quad(gpui::fill(bounds, colour));
            }
        }
        None => {
            let line = look.border_width;
            window.paint_quad(quad(
                tab,
                gpui::Corners {
                    top_left: look.radius,
                    top_right: look.radius,
                    bottom_right: px(0.),
                    bottom_left: px(0.),
                },
                look.active,
                gpui::Edges {
                    top: line,
                    right: line,
                    bottom: px(0.),
                    left: line,
                },
                look.border,
                BorderStyle::Solid,
            ));
        }
    }
}

/// Whether the theme keeps the focus of a tab bar on the selected tab, its
/// keys selecting: `tab.interaction` `QTabBar` (kde-more.md K164, K231,
/// K936). Elsewhere gpui-base's `Tabs`, whose arrows move the focus. A
/// disabled bar's tabs answer the pointer by it too ([`under_pointer`]):
/// `GtkNotebook`'s rules tell of no disabled tab's hover.
fn focus_stays_on_selected(r: &native_theme::ResolvedTheme) -> bool {
    r.tab.interaction == Some(native_theme::TabInteraction::QTabBar)
}

/// The label's bottom margin, in logical pixels, that makes a tab as high
/// as its stated padding `[above, below]`, counted from its edges, and its
/// label's `line` make it (kde-more.md K252: max(30, F + 8) where the
/// padding is half of what the height leaves, 3.5 at 13.5 pt): gpui lays
/// each length on a device pixel of `scale`, halves toward zero (gpui
/// 0.3.0 and GPUI Fast `util.rs` `round_to_device_pixel`; a border at
/// least one device pixel, `round_stroke_to_device_pixel`), so two
/// paddings of 3.5 would leave a tab 31 high. `laid` is the top border,
/// the label's top margin and the bottom border; the bottom margin takes
/// what the rounding of the others lost.
fn bottom_margin(padding: [f32; 2], line: f32, laid: [f32; 3], scale: f32) -> Pixels {
    let device = |logical: f32| round_half_toward_zero(logical * scale);
    let stroke = |logical: f32| {
        if logical == 0.0 {
            0.0
        } else {
            device(logical.max(0.0)).max(1.0)
        }
    };
    let [above, below] = padding;
    let [top, margin, under] = laid;
    let whole = device(above + line + below);
    let used = stroke(top) + device(margin) + device(line) + stroke(under);
    if scale > 0.0 {
        px((whole - used) / scale)
    } else {
        px(below - under)
    }
}

/// The values [`TabLook::of`] builds the look from; the padding top,
/// right, bottom, left.
struct TabReads {
    bar: Hsla,
    idle: Hsla,
    idle_text: Hsla,
    hover: Option<Hsla>,
    hover_text: Hsla,
    active: Hsla,
    active_text: Hsla,
    outline: FrameLine,
    radius: f32,
    min_width: Option<f32>,
    min_height: f32,
    padding: [Option<f32>; 4],
    item_gap: Option<f32>,
    indicator_color: Option<Hsla>,
    indicator_width: Option<f32>,
    indicator_side: Option<TabIndicatorSide>,
    /// An unselected tab's line at rest, hovered and pressed: its fill and
    /// thickness where `tab.indicator` states a fill for that state.
    state_lines: [Option<(Hsla, Option<f32>)>; 3],
    outward_radius: Option<f32>,
    stroke_inset: Option<f32>,
    raster_rule: Option<native_theme::RasterRule>,
}

/// The selected tab's indicator: a strip `line.width` thick across the tab's
/// outer edge on `line.side`, over its outline, as Breeze fills its strip
/// from the tab's frame rectangle (kde-more.md K164, K249: its rows 0 to 2).
/// On top it is the tab's own shape, its least height high with its round
/// top corners, of which the strip shows its rows: gpui rounds a box no
/// further than half its height, so the strip itself could not take them.
/// `bottom` is the width of the tab's bottom border, which it has none of
/// where the tab curves out at its feet; `inked` finishes what is filled.
fn indicator<E: IntoElement>(
    line: TabIndicator,
    look: &TabLook,
    bottom: Pixels,
    inked: impl FnOnce(gpui::Div) -> E,
) -> gpui::Div {
    let outside = px(-f32::from(look.border_width));
    let strip = div()
        .absolute()
        .left(outside)
        .right(outside)
        .h(line.width)
        .overflow_hidden()
        .debug_selector(|| "native-tab-indicator".into());
    let ink = div().absolute().top_0().left_0().right_0().bg(line.color);
    match line.side {
        TabIndicatorSide::Top => strip.top(outside).child(inked(
            ink.h(look.min_height)
                .rounded_tl(look.radius)
                .rounded_tr(look.radius),
        )),
        TabIndicatorSide::Bottom => strip
            .bottom(px(-f32::from(bottom)))
            .child(inked(ink.bottom_0())),
    }
}

/// The group an unselected tab's state lines follow its hover and press by.
const TAB_GROUP: &str = "native-tab-state";

/// An unselected tab's line at rest, hovered and pressed, where the theme
/// states one for a state ([`TabLook::idle_indicator`]), laid as the
/// selected tab's ([`indicator`]): `look.idle_indicator` drawn at rest,
/// the hovered and pressed ones while the tab, the group [`TAB_GROUP`], is
/// hovered or pressed; a disabled bar's tabs keep the one at rest.
fn state_indicator(
    look: &TabLook,
    bottom: Pixels,
    disabled: bool,
    ix: usize,
) -> Option<AnyElement> {
    let (hover, pressed) = if disabled {
        (None, None)
    } else {
        (look.hover_indicator, look.pressed_indicator)
    };
    let rest = look.idle_indicator;
    let base = rest.or(hover).or(pressed)?;
    let strip = indicator(base, look, bottom, |ink| {
        ink.id(("native-tab-state-ink", ix))
            .when(rest.is_none(), |ink| ink.bg(transparent_black()))
            .when_some(hover, |ink, line| {
                ink.group_hover(TAB_GROUP, move |style| style.bg(line.color))
            })
            .when_some(pressed, |ink, line| {
                ink.group_active(TAB_GROUP, move |style| style.bg(line.color))
            })
    })
    .id(("native-tab-state-line", ix))
    .debug_selector(move || format!("native-tab-state-indicator-{ix}"))
    .when_some(hover, |strip, line| {
        strip.group_hover(TAB_GROUP, move |style| style.h(line.width))
    })
    .when_some(pressed, |strip, line| {
        strip.group_active(TAB_GROUP, move |style| style.h(line.width))
    });
    Some(strip.into_any_element())
}

/// One tab of a [`TabBar`]: its label.
pub struct Tab {
    label: SharedString,
    selector: Option<String>,
}

impl Tab {
    /// A tab labelled `label`.
    #[must_use]
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            selector: None,
        }
    }

    /// The key a test looks the tab's bounds up by, as gpui's
    /// `InteractiveElement::debug_selector`.
    #[must_use]
    pub fn debug_selector(mut self, f: impl FnOnce() -> String) -> Self {
        self.selector = Some(f());
        self
    }
}

/// What a click on the tab at an index runs.
type TabClick = Rc<dyn Fn(&usize, &mut Window, &mut App)>;

/// What a dragged tab's move runs, with its index and the one it moves to.
type TabReorder = Rc<dyn Fn(usize, usize, &mut Window, &mut App)>;

/// A row of tabs drawn as `tab.*` states them, on gpui-base's headless
/// `Tabs` (role `TabList`) and `Tab` (role `Tab`, selected state, position
/// in the set, activation by click).
///
/// The bar is `tab.bar(NONE).fill`. An unselected tab is filled
/// `tab.tab(NONE).fill` and lettered in `tab.label(NONE).color`; under the pointer it is
/// `tab.tab(HOVER).fill` in place of that fill, lettered in `tab.label(HOVER).color`.
/// The selected tab is filled `tab.tab(SELECTED).fill`, lettered in
/// `tab.label(SELECTED).color` and outlined by `tab.tab(SELECTED).stroke` -- the outline on the
/// selected tab only and rounded on its top corners, as Breeze and Windows
/// draw it (docs/platform-facts.md §2.11, `border.color`,
/// `border.corner_radius`) -- and, where the theme states
/// `tab.indicator(SELECTED)`'s fill and minimum height and
/// `tab.indicator_side`, by a line that thick along that edge
/// ([`TabIndicator`]). Where the theme states `active_outward_corner_radius`,
/// the selected tab curves out into the bar's bottom edge at both feet, as
/// WinUI 3's `TabView` draws it (docs/platform-facts.md §2.11,
/// `active_outward_corner_radius`): its outline has no bottom edge, and at
/// each foot a flare -- the square of that radius beside the foot less the
/// quarter disc of the same radius, filled `tab.tab(SELECTED).fill` -- spreads
/// its fill into the bar, the outline running on down the curve to the bar's
/// bottom edge. The flares are painted after every tab, over a hovered
/// neighbour too, and inside the row's clip, so a tab scrolled away takes
/// its flares with it; the row keeps that radius free at both ends, so the
/// end tabs' flares show, and beside a selected tab scrolled just into view.
/// Where the theme states `tab.separator`'s fill and width for the flags of
/// the two, a line lies on the boundary of two neighbours, its margin above
/// and below it.
/// Nothing else marks the selected tab: gpui-component's own
/// variants add a primary underline or a frame in `border`
/// (tab/tab.rs, `TabVariant`), whatever the platform draws. Every tab is at
/// least `tab.tab(NONE).min_size`'s width by its height, its label the stated padding
/// from the tab's edges, the outline inside it, so a tab is no larger for an outline (inside
/// the outline, gpui-component's 0.75 rem at the theme's font size at a side left
/// unstated), in `tab.label`'s family, size, weight and style, `item_gap` from its neighbours (none
/// where unstated, as gpui-component's). Where the theme measures text as
/// Qt does (`typography.text_metrics`), a label is as wide as Qt's natural
/// width of its text in the system's face of its font (feature `system-fonts`, Linux
/// and FreeBSD; kde-more.md K257), so a text-only kde-breeze tab is
/// max(80, W + 16) wide, and where the theme states the label's baseline
/// too, its text starts where Qt starts the pen of a text it centres across
/// the tab, on Qt's advance of it (K325); else as gpui lays the text out. The tabs scroll sideways where they
/// do not fit, a clicked tab into view
/// ([`track_scroll`](Self::track_scroll)), or wrap onto a further row with
/// [`wrap`](Self::wrap); a [`suffix`](Self::suffix) follows them. A vertical
/// mouse wheel scrolls them sideways too: gpui turns it so on a row that
/// scrolls on one axis alone (gpui `src/elements/div.rs:3478-3486`), as
/// gpui-component 0.9.1's `TabBar`, whose row locks its axis, does by a wheel
/// mask (`tab/tab_bar.rs:691`, `:697`).
///
/// The focus is gpui-base's `Tabs` list's, one tab stop that Tab enters on
/// the selected tab. A left click on an enabled tab activates and focuses
/// it, as gpui-base's `Tab` does (gpui-base 0.12.0 `src/tabs.rs:196-207`); a
/// right or a middle press moves no focus. Under `tab.interaction`
/// `QTabBar` (kde-breeze) the left press activates it, before the release
/// (kde-more.md K976). Left, Right, Home and End move
/// the focus alone, round from one end to the other, as gpui-base's `Tabs`
/// does, but where the theme states a focus indicator for a selected tab
/// and none for an unselected one (kde-breeze), whose platform has no
/// focused tab that is not the selected one: there they select the tab,
/// through [`on_click`](Self::on_click), and the focus goes with it,
/// stopping at the ends, as QTabBar's Left and Right do. The tab that has it
/// shows the theme's focus ring
/// (`focus_ring.stroke`'s colour and width) as a band inside its edge, over
/// its fills, as wide as the ring, and a 0.8.0 theme's second ring
/// (`focus_ring.inner_stroke`) as a band inward from it, in the ring's
/// stated corners, else the tab's; its offset is the band's
/// ([`TabLook::ring_unmapped`]). Where the theme says the
/// platform shows its ring for keyboard focus only (`focus_ring.trigger` is
/// `FocusTrigger::KeyboardOnly`: kde-breeze, windows-11, material-3) or states
/// no trigger (adwaita, the macOS presets: the tab's own is
/// `OwnTrigger::KeyboardOnly`), the ring shows only for a focus that followed
/// a key press: a click draws none, and clears a keyboard ring on another
/// tab, since it moves the focus; where it says `FocusTrigger::Always` (ios),
/// a click focuses and rings the tab. Under `tab.interaction` `QTabBar`
/// (kde-breeze) a click on a bar that has no focus gives it none, Tab and
/// the application's call alone do, and a click on a bar that has it moves
/// it to the tab clicked (kde-more.md K1009). There a notch of the wheel over
/// the bar makes the tab before or after the current one current, stopping
/// at the ends, parts of a notch adding up, and a touchpad's scroll chooses
/// none, sideways scrolling the strip (K937); under no other rule does the
/// wheel choose a tab. The strip scrolls the tab the focus
/// moves to into view. Where the indicator is an underline, it spans the
/// label's text box and half a pixel more on each side, centred in the tab's
/// box inset by the label's room, as KDE's in its text rect (kde-more.md
/// K164, confirmed by K341). A
/// tab here has no close button and its label is never elided, so neither
/// of the cases K341 measured besides arises: the text rect a close button
/// narrows, and the line KDE draws past an elided label into the next tab.
///
/// Under `tab.layout` `QTabBar` (kde-breeze), a strip whose tabs do not fit
/// ends 1 before two scroll buttons at its trailing end, from the frame
/// after the one that finds them overflowing; a press on one scrolls the
/// strip by a tab, under `tab.interaction` `QTabBar` back to 8 from its
/// leading edge, and a held one repeats (kde-more.md K815, K1000, K1001;
/// `scroll::buttons`). Under `tab.layout` `GtkNotebook` (adwaita), from the
/// frame after the one that finds the tabs overflowing, one scroll button
/// stands at each end of the strip, the bar's height, its arrow pointing to
/// its own end, and the bar's padding is not laid at either end; between
/// them only whole tabs show, as many as fit, widened to share the room,
/// the first and the last 1 under the buttons; no menu button
/// (gnome-black-box.md GN-77; `scroll::end_buttons`). The strip moves only
/// when the current tab becomes one it does not show, by whole tabs, as
/// far as puts that tab in the slot at the end it came in from, in the
/// frame that draws it (native-theme `TabLayout::GtkNotebook`, "The strip's
/// motion"; `scroll::Paging::follow`).
///
/// Under `tab.interaction` `GtkNotebook` (adwaita; gnome-black-box.md
/// GN-81), with an [`on_click`](Self::on_click): a left press on the
/// forward button makes the next tab current at the press, on the back one
/// the previous, never going round, the button at that end disabled; held,
/// it steps again about 500 ms after the press and then about every
/// 250 ms, until that end or the release; a right press makes the last tab
/// current, or the first; a middle press none. Every such press gives the
/// focus to the bar, on its current tab, and no ring, the buttons never
/// holding it (`scroll::Press`). With a tab focused, Left and Right
/// (swapped right to left) and Control with Page Up and Page Down make the
/// previous and the next tab current, going round, Home the first and End
/// the last, the focus going with it (`notebook_key`). The wheel over the
/// tabs chooses no tab and moves no strip. Under no such rule a left press
/// on a notebook's button scrolls the strip by a tab, the current tab kept.
///
/// Right to left ([`LayoutDirection::global`]), the tabs run from the
/// bar's right edge, each one's `border.padding` sides mirrored and the
/// suffix at the bar's left end; the arrow keys step as gpui-base's `Tabs`
/// steps them (the next tab lies to the left), and where the tabs overflow
/// the strip scrolls from its origin, as gpui-component's tab bar does.
///
/// Where the application lets the tabs be moved
/// ([`on_reorder`](Self::on_reorder)), under `tab.interaction` `QTabBar` a
/// drag reorders them as KDE's movable `QTabBar` does, no preview and no drop
/// marker drawn, the tabs sliding into their slots over
/// `timings.tab_slide` (kde-more.md K1175, K1178 to K1180, K1228, K1229).
///
/// A tab's `margin` is paint alone: its box, fill, line and corners, and the
/// curves at its feet are drawn that far inside the sides of its place, over
/// its neighbours where negative: the selected tab then over both, another
/// one over the one before it; the place, the label, the indicator and the
/// focus ring stay.
///
/// A disabled bar ([`disabled`](Self::disabled)) draws every part at its
/// state with `DISABLED`, a tab under the pointer with `HOVER` too where the
/// theme states `tab.interaction` `QTabBar` (kde-breeze; elsewhere a
/// disabled bar's tabs answer no pointer), each dimmed by
/// `colors.disabled_opacity` where the theme states it no disabled look.
///
/// The bar stands on a line, laid before its tabs. Under `tab.layout`
/// `QTabBar` (kde-breeze) it is the bottom side of `tab.bar`'s stroke: on
/// a bar alone its last device row, which the tabs' fills cover, shown
/// beside them and through a translucent hover fill (kde-more.md K249;
/// below 1 aliased and clipped to the bar's device rows, K440); over its
/// pages ([`over_pages`](Self::over_pages)) in the row under the tabs
/// (K813, K814, K1008; `line::Rows`). Under `tab.layout` `GtkNotebook` it
/// is the same side as thick as stated on the bar's last rows, across the
/// whole bar, taking no room, a tab with no fill showing it
/// (gnome-black-box.md GN-46, GN-78). Under no stated layout it is the same
/// side too at the bar's bottom, over the resting tabs' fills and open under
/// the selected tab, and where `tab.bar` states no stroke
/// gpui-component's, 1 px in its `border` token at the bar's bottom, over
/// the resting tabs' fills and covered by the selected tab's, none
/// under a selected tab that curves out at its feet, and none over its pages.
/// [`on_part_bounds`](Self::on_part_bounds) is told its bounds as
/// [`Part::TabBarLine`].
///
/// The bar's own style (`Styled`) is the caller's: its inset. Without a
/// native theme, or with a length that is not finite, it renders
/// gpui-component's `TabBar`.
pub struct TabBar {
    id: ElementId,
    tabs: Vec<Tab>,
    selected: usize,
    on_click: Option<TabClick>,
    suffix: Option<AnyElement>,
    style: StyleRefinement,
    observer: Option<PartBounds>,
    wrap: bool,
    scroll: Option<ScrollHandle>,
    disabled: bool,
    /// Whether it reads its tabs' labels with mnemonics
    /// ([`TabBar::mnemonics`]).
    mnemonics: bool,
    /// Where it stands over its pages ([`TabBar::over_pages`]); alone
    /// where `None`.
    pages: Option<TabPages>,
    /// What a dragged tab's move runs ([`TabBar::on_reorder`]).
    on_reorder: Option<TabReorder>,
}

impl TabBar {
    /// A new, empty bar.
    #[must_use]
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            tabs: Vec::new(),
            selected: 0,
            on_click: None,
            suffix: None,
            style: StyleRefinement::default(),
            observer: None,
            wrap: false,
            scroll: None,
            disabled: false,
            mnemonics: false,
            pages: None,
            on_reorder: None,
        }
    }

    /// Lets the tabs be moved by a drag, as `QTabBar::setMovable` does,
    /// under `tab.interaction` `QTabBar` (kde-breeze; native-theme
    /// `TabInteraction::QTabBar`, "A drag"); under every other rule, and on
    /// a disabled bar or one that wraps, a drag moves nothing. Where
    /// gpui-component's bar stands in, its own `TabBar::on_reorder`, which
    /// moves a tab at the drop.
    ///
    /// `handler` is called with the dragged tab's index, `from`, and the
    /// index it moves to, `to`: the application removes its tab at `from`
    /// and inserts it at `to`, and keeps its selected index on the same tab,
    /// before the bar is drawn again. Under `QTabBar` it is called each time
    /// the dragged tab and a neighbour swap places, as `QTabBar::tabMoved`
    /// is, `to` always that neighbour's index, and a bar whose labels do not
    /// follow ends the drag, every tab in its slot; from gpui-component's
    /// bar `to` may be any index, `from` itself among them.
    ///
    /// A left press on a tab makes it current at the press, through
    /// [`on_click`](Self::on_click) (kde-more.md K976, K1175), which a press
    /// on the tab already selected does not call. Once the
    /// pointer has moved more than `timings.drag_threshold_px` from the
    /// press, as the Manhattan length (gpui's own 2 px where the theme
    /// states none), the tab follows the pointer across, drawn over the
    /// others in its selected look, its slot left in the bar's ground; no
    /// preview and no drop marker are drawn (K1175). Where its leading edge
    /// passes a neighbour's middle the two swap, the neighbour sliding from
    /// where it is drawn into the dragged tab's old slot over
    /// `timings.tab_slide` on its curve, the other tabs still (K1178). At
    /// the release the tab slides from where it was dropped into its slot,
    /// over that duration times the distance over its width (K1179); a
    /// `tab_slide` of 0 ms, none stated, or an application asking for less
    /// motion puts it there at once. The
    /// dragged tab shows the focus line only where the bar has the focus
    /// and, at the drag's start, it stood at the bar's column 1, in the
    /// colour its line had then, or no tab stood there, the full line;
    /// after the release the sliding tab shows it where the left end of its
    /// drawn box lies over its own slot, fading in by the tab's `FOCUSED`
    /// fade where that starts to hold (K1180, K1228, K1229). Not measured,
    /// and so as this bar does it: a drag past the bar's ends (not held),
    /// in a scrolled strip, which stays where it is during the drag, over
    /// its pages or in document mode, and a neighbour passed again while it
    /// still slides (its slide starts again from where it is drawn).
    #[must_use]
    pub fn on_reorder(
        mut self,
        handler: impl Fn(usize, usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_reorder = Some(Rc::new(handler));
        self
    }

    /// Stands over its pages, framed or in document mode, as a
    /// `QTabWidget` holds its bar, where it stands alone without this.
    /// Under `tab.layout` `QTabBar` (kde-breeze) the bar is then as high as
    /// its tabs and its line, which lies in the row under the tabs, open
    /// under the selected tab where that tab's stroke has no bottom side,
    /// the tab's fill and side lines running on down to the line's bottom,
    /// and the bar lays its stated padding (kde-more.md K249, K813, K814,
    /// K1008; [`TabPages`]). Under `tab.layout` `GtkNotebook` it changes
    /// nothing: a `GtkNotebook`'s bar is the one over its pages, its line
    /// taking no room (native-theme `TabLayout::GtkNotebook`). Where the
    /// theme leaves `tab.layout` unstated (`ResolvedTheme`'s `tab.layout` is
    /// `None`: every bundled theme but kde-breeze and adwaita), and only
    /// there, the bar then draws no line, and the application draws what
    /// parts it from its pages, a [`Separator`](super::Separator) under it
    /// as native-theme's showcase does.
    #[must_use]
    pub fn over_pages(mut self, pages: TabPages) -> Self {
        self.pages = Some(pages);
        self
    }

    /// Reads its tabs' labels as KDE's Qt reads them: `&x` marks x as the
    /// tab's mnemonic and `&&` is a literal `&`
    /// (`native_theme::fonts::qt_mnemonic`), each label shown with its marks
    /// stripped. Where the theme states a mnemonic mode
    /// (`typography.mnemonic_underline`), Alt and a tab's letter makes it
    /// the current one through [`on_click`](Self::on_click), wherever the
    /// focus is in its window, the focus staying where it was; the current
    /// tab's letter does nothing (kde-more.md K624). Tabs and other controls
    /// sharing a letter, those of another tab bar and menu titles among
    /// them, take their turns, the current tab's turn doing nothing (K649,
    /// K660, K678; `native_theme::fonts::mnemonic_in_window`). A disabled
    /// bar's tabs neither react nor count (K623). Without it the labels show
    /// as written, `&` included.
    #[must_use]
    pub fn mnemonics(mut self) -> Self {
        self.mnemonics = true;
        self
    }

    /// Offers each tab whose label marks a letter (`marks`, by index) to
    /// its window's mnemonics, its probe (`probes`) telling a dialog's tabs
    /// from those under it.
    fn offer_marks(
        &self,
        marks: &[Option<char>],
        probes: &[gpui::FocusHandle],
        window: &mut Window,
        cx: &mut App,
    ) {
        use native_theme::fonts::{MnemonicControl, MnemonicControlKind, MnemonicEffect};

        for (ix, (mark, probe)) in marks.iter().zip(probes).enumerate() {
            if mark.is_none() {
                continue;
            }
            let kind = MnemonicControlKind::Tab {
                current: ix == self.selected,
            };
            let control = MnemonicControl::new(*mark, !self.disabled, true, kind);
            let click = self.on_click.clone();
            let act: super::mnemonic::Act = Rc::new(move |effect, window, cx| {
                if let (MnemonicEffect::ShowTab, Some(click)) = (effect, &click) {
                    click(&ix, window, cx);
                }
            });
            let id = (self.id.clone(), format!("mnemonic-{ix}"));
            super::mnemonic::offer(id, control, Some(probe), act, window, cx);
        }
    }

    /// Whether the whole bar is disabled: its tabs take no click, no focus
    /// and no wheel, and a focus one has goes to the next Tab stop. The
    /// [`suffix`](Self::suffix) stays as it is given.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Hands `observer` the bounds of each tab, as [`Part::Tab`] with its
    /// index, as a frame lays them out ([`PartBounds`]), and the part of it
    /// the strip shows, as [`Part::TabSeen`]; and the line the bar stands
    /// on, as [`Part::TabBarLine`].
    #[must_use]
    pub fn on_part_bounds(mut self, observer: PartBounds) -> Self {
        self.observer = Some(observer);
        self
    }

    /// Adds a tab.
    #[must_use]
    pub fn child(mut self, tab: Tab) -> Self {
        self.tabs.push(tab);
        self
    }

    /// Adds the tabs, in order.
    #[must_use]
    pub fn children(mut self, tabs: impl IntoIterator<Item = Tab>) -> Self {
        self.tabs.extend(tabs);
        self
    }

    /// The index of the selected tab.
    #[must_use]
    pub fn selected_index(mut self, ix: usize) -> Self {
        self.selected = ix;
        self
    }

    /// Called with the index of the tab clicked, after the bar has asked for
    /// that tab to be scrolled into view on the next frame
    /// ([`track_scroll`](Self::track_scroll)).
    ///
    /// With the mouse that is at the release, on the tab pressed; under
    /// `tab.interaction` `QTabBar` (kde-breeze), on every bar that is not
    /// disabled, at the left press, before the release, wherever the pointer
    /// goes until then (kde-more.md K976). There a press on the tab already
    /// selected calls nothing; under every other rule a click on it does.
    #[must_use]
    pub fn on_click(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    /// Tracks the tabs' sideways scroll with `handle`. Without one, the bar
    /// keeps a handle of its own.
    ///
    /// Where an [`on_click`](Self::on_click) handler is set, a click on a tab
    /// asks the handle to scroll the tab at that index into view
    /// (`ScrollHandle::scroll_to_item`) before the handler runs. The focus
    /// moving to a tab, from a key or a press, asks the handle to scroll that
    /// tab into view too; where the press focuses the tab, the strip has
    /// scrolled to it by the time the handler runs, and on a click with no
    /// handler. Under `tab.interaction` `QTabBar` the handler runs at the press,
    /// after the press gave the tab the focus and before the strip has
    /// scrolled; a press on a bar that has no focus focuses nothing
    /// (kde-more.md K1009), so there a click with no handler reveals
    /// nothing. A
    /// reveal the handler asks for itself still replaces the bar's, and a
    /// handler that reorders or removes tabs reveals whichever tab is then at
    /// that index. Under [`wrap`](Self::wrap) the tabs do not scroll, so a
    /// click reveals nothing. The bar first shown and a change of the
    /// selected index, of the strip's width or of the tabs scroll the
    /// selected tab just into view, as `QTabBar` keeps its current tab
    /// visible when it changes, when the bar is shown or resized and when
    /// its tabs change (not measured); a frame that changes none of them
    /// leaves the strip where it was scrolled. Use `handle` to reveal a tab
    /// otherwise.
    #[must_use]
    pub fn track_scroll(mut self, handle: &ScrollHandle) -> Self {
        self.scroll = Some(handle.clone());
        self
    }

    /// Wraps the tabs onto a further row where the bar is too narrow for
    /// them, instead of scrolling them sideways.
    #[must_use]
    pub fn wrap(mut self) -> Self {
        self.wrap = true;
        self
    }

    /// An element after the tabs, at the bar's end.
    #[must_use]
    pub fn suffix(mut self, suffix: impl IntoElement) -> Self {
        self.suffix = Some(suffix.into_any_element());
        self
    }

    fn fallback(self) -> AnyElement {
        let (on_click, disabled) = (self.on_click, self.disabled);
        gpui_component::tab::TabBar::new(self.id)
            .children(self.tabs.into_iter().map(|tab| {
                let item = gpui_component::tab::Tab::new()
                    .label(tab.label)
                    .disabled(disabled);
                match tab.selector {
                    Some(selector) => item.debug_selector(|| selector),
                    None => item,
                }
            }))
            .selected_index(self.selected)
            .when_some(self.scroll.as_ref(), |bar, handle| bar.track_scroll(handle))
            .when_some(on_click, |bar, on_click| {
                bar.on_click(move |ix, window, cx| on_click(ix, window, cx))
            })
            .when_some(self.on_reorder, |bar, on_reorder| {
                bar.on_reorder(move |from, to, window, cx| on_reorder(from, to, window, cx))
            })
            .when_some(self.suffix, |bar, suffix| bar.suffix(suffix))
            .refine_style(&self.style)
            .into_any_element()
    }
}

impl Styled for TabBar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// What `tab.tab` states of an unselected tab's fill at its `position` in
/// the bar and of how it changes: the fill, its corners, its margin and the
/// fades alone, and no fill on a selected tab.
fn idle_fill(
    r: &native_theme::ResolvedTheme,
    state: native_theme::WidgetState,
    position: native_theme::GroupPosition,
) -> native_theme::PartStyle {
    use native_theme::{PartStated, PartStyle, TabQuery, WidgetState};
    let tab = r.tab.tab(TabQuery::new(state).position(position));
    let mut part = PartStyle::default();
    let mut kept = PartStated::TRANSITION | PartStated::FADES;
    if !state.contains(WidgetState::SELECTED) {
        kept |= PartStated::FILL | PartStated::CORNERS;
        part.fill = tab.fill;
        part.corners = tab.corners;
        part.margin = tab.margin;
    }
    part.transition = tab.transition;
    part.fades = tab.fades;
    part.stated = tab.stated & kept;
    part
}

/// Farther than any strip scrolls, in px: gpui takes it back to how far the
/// strip does.
const FARTHEST: f32 = 1.0e6;

/// What a [`TabBar`] last made its current tab visible for: the layout's
/// direction, the tab, the strip's width and the tabs' labels.
#[derive(PartialEq)]
struct Shown {
    rtl: bool,
    selected: usize,
    width: Pixels,
    labels: Vec<SharedString>,
}

/// A box of no size, laid after the strip, that reads the strip's width as
/// this frame lays it out (`scroll`'s bounds, set as the strip is
/// prepainted): where it differs from the width `current` last took, it
/// takes it and scrolls the current tab `selected` just into view in the
/// next frame, which it asks for (`wrap`: a bar that wraps does not
/// scroll). A render reads the bounds of the frame before it, so a width
/// gpui's layout alone changed would else be seen first by whatever render
/// comes next, a wheel over the strip or a fade among them, and the strip
/// would jump back to the current tab then. Right to left the strip's right
/// end keeps its tab: gpui's offset counts from the left one.
fn width_probe(
    current: gpui::Entity<Option<Shown>>,
    scroll: ScrollHandle,
    selected: usize,
    total: usize,
    wrap: bool,
) -> impl IntoElement {
    canvas(
        move |_, window, cx| {
            let width = scroll.bounds().size.width;
            let changed = current.update(cx, |shown, _| match shown {
                Some(shown) if shown.width != width => {
                    Some((shown.rtl, std::mem::replace(&mut shown.width, width)))
                }
                _ => None,
            });
            let Some((rtl, was)) = changed.filter(|_| !wrap) else {
                return;
            };
            let (at, end) = (scroll.offset(), f32::from(scroll.max_offset().x));
            let moves = rtl && f32::from(was) > 0.0 && f32::from(at.x) > -end;
            if moves {
                let by = f32::from(width) - f32::from(was);
                scroll.set_offset(point(px(f32::from(at.x) + by), at.y));
            }
            if selected < total {
                scroll.scroll_to_item(selected);
            }
            if moves || selected < total {
                window.request_animation_frame();
            }
        },
        |_, (), _, _| {},
    )
    .absolute()
    .size(px(0.))
}

impl RenderOnce for TabBar {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // Each tab's mark, and its label as written where it marks one, for
        // the line under the mark.
        let (marks, written): (Vec<Option<char>>, Vec<Option<SharedString>>) = if self.mnemonics {
            self.tabs
                .iter_mut()
                .map(|tab| {
                    let mark = super::mnemonic::mark_of(&tab.label);
                    let written = mark.map(|_| tab.label.clone());
                    tab.label = super::mnemonic::shown(&tab.label, true);
                    (mark, written)
                })
                .unzip()
        } else {
            (Vec::new(), Vec::new())
        };
        let disabled = self.disabled;
        let state = if disabled {
            native_theme::WidgetState::DISABLED
        } else {
            native_theme::WidgetState::NONE
        };
        let chosen = state | native_theme::WidgetState::SELECTED;
        let look = ThemeSource::of(cx).and_then(|t| t.look(|r| TabLook::at(r, state)));
        let Some(look) = look else {
            return self.fallback();
        };
        // Without a tracked handle the bar keeps one, to reveal a clicked
        // tab, as gpui-component's does (tab/tab_bar.rs:738-746).
        let scroll = self.scroll.clone().unwrap_or_else(|| {
            window
                .use_keyed_state(format!("{}-scroll", self.id), cx, |_, _| {
                    ScrollHandle::new()
                })
                .read(cx)
                .clone()
        });
        let view = window.current_view();
        // A left press makes the tab current where the theme states
        // `QTabBar`'s rules (kde-more.md K976), else a click does.
        let by_press = !disabled
            && ThemeSource::of(cx).is_some_and(|ThemeSource::Next(r)| {
                r.tab.interaction == Some(native_theme::TabInteraction::QTabBar)
            });
        // A drag moves the tabs where the application lets it under the same
        // rules (`on_reorder`). Its tabs' slides, those ended forgotten, and
        // the number each tab's kept state goes by, its index until a swap
        // moves it (`drag::Moving`).
        let movable = by_press
            && self.on_reorder.is_some()
            && !self.wrap
            && ThemeSource::of(cx).is_some_and(|ThemeSource::Next(r)| {
                r.tab.layout != Some(native_theme::TabLayout::GtkNotebook)
            });
        let now = cx.background_executor().now();
        let moving = window.use_keyed_state(format!("{}-moving", self.id), cx, |_, _| {
            drag::Moving::default()
        });
        let labels: Vec<SharedString> = self.tabs.iter().map(|tab| tab.label.clone()).collect();
        let (numbers, dragged, sliding) = moving.update(cx, |moving, _| {
            if !movable {
                moving.stop();
            }
            moving.settle(now);
            moving.shows(labels);
            let numbers: Vec<usize> = (0..self.tabs.len()).map(|ix| moving.number(ix)).collect();
            (numbers, moving.drag, moving.sliding(now))
        });
        if sliding {
            window.request_animation_frame();
        }
        // A probe inside each tab, not a tab stop, whose handle is within the
        // focused element while its tab has the focus
        // (`FocusHandle::within_focused`): where the focus moves to a tab,
        // the strip scrolls to it. The focused tab is the one whose probe
        // alone is within the focus: where an element round the bar has it,
        // every probe is, and the strip stays where it is.
        let probes: Vec<gpui::FocusHandle> = numbers
            .iter()
            .map(|number| {
                window
                    .use_keyed_state(format!("{}-probe-{number}", self.id), cx, |_, cx| {
                        cx.focus_handle().tab_stop(false)
                    })
                    .read(cx)
                    .clone()
            })
            .collect();
        let mut within = probes
            .iter()
            .enumerate()
            .filter(|(_, p)| p.within_focused(window, cx))
            .map(|(ix, _)| ix);
        let focused = match (within.next(), within.next()) {
            (Some(ix), None) => Some(ix),
            _ => None,
        };
        self.offer_marks(&marks, &probes, window, cx);
        // The row of a disabled bar holds a handle, not a Tab stop, by which
        // the focus is kept out of it from the frame after the first.
        let row_focus = window
            .use_keyed_state(format!("{}-row", self.id), cx, |_, cx| {
                cx.focus_handle().tab_stop(false)
            })
            .read(cx)
            .clone();
        if disabled && focused.is_some() {
            window.defer(cx, |window, _| window.refresh());
        }
        super::inert::keep_focus_out(&row_focus, disabled, window, cx);
        let focused = focused.filter(|_| !disabled);
        // The bar first shown, a change of the current tab, from anywhere,
        // or of the tabs scrolls the current tab just into view, as
        // `QTabBar` keeps its current tab visible (not measured); a change
        // of the strip's width does so from the frame that lays it out
        // (`width_probe`). The focus moved to a tab in the same frame
        // scrolls to that tab after it. A swap under a drag scrolls nothing,
        // and neither does the tab a press revealed already before it told
        // the handler, which may have asked for another.
        let selected = self.selected;
        let revealed =
            window.use_keyed_state(format!("{}-revealed", self.id), cx, |_, _| None::<usize>);
        let told = revealed.update(cx, |revealed, _| revealed.take());
        let current = window.use_keyed_state(format!("{}-current", self.id), cx, |_, _| None);
        let rtl = LayoutDirection::global(cx).is_rtl();
        let shown = Shown {
            rtl,
            selected,
            width: current
                .read(cx)
                .as_ref()
                .map_or_else(|| scroll.bounds().size.width, |shown: &Shown| shown.width),
            labels: self.tabs.iter().map(|tab| tab.label.clone()).collect(),
        };
        if current.read(cx).as_ref() != Some(&shown) {
            let known = told == Some(selected)
                && current
                    .read(cx)
                    .as_ref()
                    .is_some_and(|was| was.labels == shown.labels);
            // A strip turned round, or never laid out, begins at its first
            // tab; right to left that is gpui's farthest offset, which it
            // brings within the strip's room after the tab is in view
            // (elements/div.rs, `clamp_scroll_position`).
            let turned = current.read(cx).as_ref().map_or_else(
                || rtl && scroll.bounds().size.width <= px(0.0),
                |was| was.rtl != rtl,
            );
            if !self.wrap && turned {
                let start = if rtl { -FARTHEST } else { 0.0 };
                scroll.set_offset(point(px(start), scroll.offset().y));
            }
            current.update(cx, |v, _| *v = Some(shown));
            if !self.wrap && selected < self.tabs.len() && dragged.is_none() && !known {
                scroll.scroll_to_item(selected);
            }
        }
        let last = window.use_keyed_state(format!("{}-focused", self.id), cx, |_, _| None::<usize>);
        if *last.read(cx) != focused {
            last.update(cx, |v, _| *v = focused);
            if let Some(ix) = focused.filter(|_| dragged.is_none() && told != focused) {
                scroll.scroll_to_item(ix);
            }
        }
        let by_key = super::focus_followed_key((self.id.clone(), "focus-visible"), window, cx);
        let ring_fades: Vec<super::ring_fade::RingFade> = numbers
            .iter()
            .map(|number| {
                let id = format!("{}-focus-ring-{number}", self.id);
                super::ring_fade::RingFade::of(id, window, cx)
            })
            .collect();
        // How far the line under each tab's label has come or gone, and which
        // of the tabs' hover fills went off last. The released tab's line
        // goes at once where the left end of its drawn box leaves its own
        // slot, its clock begun again from nothing, so that it fades in from
        // nothing where it comes back (K1229).
        let hidden =
            (0..self.tabs.len()).find(|ix| moving.read(cx).released_line(*ix, now) == Some(false));
        let hides = hidden.filter(|_| !moving.read(cx).line_hidden);
        if hides.is_some() {
            moving.update(cx, |moving, _| moving.line_hidden = true);
        }
        let line_clocks: Vec<super::frame::Clocks> = numbers
            .iter()
            .enumerate()
            .map(|(ix, number)| {
                let clocks =
                    window.use_keyed_state(format!("{}-line-{number}", self.id), cx, |_, _| {
                        super::frame::Clocks::default()
                    });
                if hides == Some(ix) {
                    clocks.update(cx, |clocks, _| *clocks = super::frame::Clocks::default());
                }
                clocks.read(cx).clone()
            })
            .collect();
        let fills = window
            .use_keyed_state(format!("{}-fills", self.id), cx, |_, _| {
                super::frame::Group::default()
            })
            .read(cx)
            .clone();
        let rtl = LayoutDirection::global(cx).is_rtl();
        // Right to left, a strip that scrolls is pushed against its right
        // edge until it overflows (below).
        let push_end = rtl && !self.wrap;
        // A strip's paging and the handle it lays whole tabs under (below),
        // kept here, before the theme is read.
        let paging_state = window.use_keyed_state(format!("{}-paging", self.id), cx, |_, _| {
            scroll::Paging::default()
        });
        let paged_handle =
            window.use_keyed_state(format!("{}-paged", self.id), cx, |_, _| ScrollHandle::new());
        // The strip follows a new current tab, in the frame that draws it
        // (`scroll::Paging::follow`); the current tab a held notebook scroll
        // button steps from and that button's repeat (`scroll::Press`).
        // Under any other layout the paging is forgotten, so a theme laying
        // GTK's notebook again starts from no buttons; tabs removed past the
        // one the strip is held to hold it to the last (`Paging::within`).
        let notebook = ThemeSource::of(cx).is_some_and(|ThemeSource::Next(r)| {
            r.tab.layout == Some(native_theme::TabLayout::GtkNotebook)
        });
        let followed = if notebook {
            paging_state
                .read(cx)
                .within(self.tabs.len())
                .follow(selected, self.tabs.len())
        } else {
            scroll::Paging::default()
        };
        if *paging_state.read(cx) != followed {
            paging_state.update(cx, |now, _| *now = followed);
            if !notebook {
                paged_handle.update(cx, |handle, _| *handle = ScrollHandle::new());
            }
        }
        let current_tab =
            window.use_keyed_state(format!("{}-current-tab", self.id), cx, |_, _| selected);
        if *current_tab.read(cx) != selected {
            current_tab.update(cx, |current, _| *current = selected);
        }
        let tab_count =
            window.use_keyed_state(format!("{}-tab-count", self.id), cx, |_, _| self.tabs.len());
        if *tab_count.read(cx) != self.tabs.len() {
            tab_count.update(cx, |count, _| *count = self.tabs.len());
        }
        let page_held = window.use_keyed_state(format!("{}-page-held", self.id), cx, |_, _| {
            None::<gpui::Task<()>>
        });
        // A held button's repeat ends once the strip no longer pages, the
        // bar turns disabled or the theme no longer states the notebook's
        // press.
        let notebook_press = ThemeSource::of(cx).is_some_and(|ThemeSource::Next(r)| {
            r.tab.interaction == Some(native_theme::TabInteraction::GtkNotebook)
        });
        if (!followed.shown || disabled || !notebook_press) && page_held.read(cx).is_some() {
            page_held.update(cx, |held, _| *held = None);
        }
        // Read again: the keyed handles took `cx` mutably.
        let Some(theme) = ThemeSource::of(cx) else {
            return self.fallback();
        };
        let Some(font) = theme.label_font(|r| r.tab.label(state), "tab.label(NONE)") else {
            return self.fallback();
        };
        // A tab's own ring where the theme states one, at the tab's selected
        // state or not; else the global ring.
        let tab_ring = |at: native_theme::WidgetState| {
            theme.ring(
                by_key,
                super::OwnTrigger::KeyboardOnly,
                move |r, focus| r.tab.tab(focus | at),
                super::RingHomes::TAB,
            )
        };
        let (idle_ring, selected_ring) = (tab_ring(state), tab_ring(chosen));
        let rings: Vec<Option<super::FocusRing>> = ring_fades
            .iter()
            .enumerate()
            .map(|(ix, fade)| {
                let ring = if ix == self.selected {
                    selected_ring
                } else {
                    idle_ring
                };
                fade.drawn(ring.filter(|_| focused == Some(ix)), window, cx)
            })
            .collect();
        // Where the tab's indicator is an underline, the line under the
        // focused tab's label in place of the ring: `tab.tab` at the focused
        // state, selected or not (kde-breeze states it on a selected tab
        // alone, K164), coming and going by the tab's fades: under the tab
        // selected now alone, as a tab no longer selected states none (K203).
        let ThemeSource::Next(r) = theme;
        // A released tab whose line is gone is read as unfocused (K1229).
        let mut lines: Vec<_> = line_clocks
            .iter()
            .enumerate()
            .map(|(ix, clocks)| {
                let at = if ix == self.selected { chosen } else { state };
                let lined = focused == Some(ix) && hidden != Some(ix);
                super::underline::Underline::fading(
                    r,
                    (lined.then_some(by_key), at),
                    super::RingHomes::TAB,
                    |r, s| r.tab.tab(s),
                    clocks,
                    window,
                    cx,
                )
            })
            .collect();
        // The dragged tab is the picture taken in the drag's first frame and
        // kept until the release (K1229; `drag::Picture`), no line in it
        // without the bar's focus.
        let picture = dragged.map(|drag| {
            let line = drag.line.unwrap_or_else(|| match drag.picture {
                drag::Picture::Own => lines.get(drag.tab).copied().flatten(),
                drag::Picture::Full => focused.and_then(|_| {
                    super::underline::Underline::shown(
                        r,
                        by_key,
                        chosen,
                        super::RingHomes::TAB,
                        |r, s| r.tab.tab(s),
                    )
                }),
                drag::Picture::None => None,
            });
            (drag.tab, line)
        });
        if let Some((tab, picture)) = picture
            && let Some(line) = lines.get_mut(tab)
        {
            *line = picture;
        }
        // An unselected tab's fill, at rest and under the pointer, and its
        // fade between them (K57, K198), as an unselected tab draws no line;
        // the hovered fill lies over the bar, as Breeze paints it. A selected
        // tab has none, and keeps the fade's progress. A disabled bar's tabs
        // do not fade. Read for each tab's place in the bar, as the corners
        // at a row's two ends may be others than between them
        // (docs/platform-facts.md §2.11, `border.corner_radius`, KDE).
        let parts = |at, position| {
            let part = |at| Dim::of(r).part(at, |s| idle_fill(r, s, position));
            if disabled {
                super::FrameParts::inert(at, focus_stays_on_selected(r), part)
            } else {
                super::FrameParts::of(at, part)
            }
        };
        let fading = |at, position| {
            super::frame::Fading::of(r, at, move |r, s| idle_fill(r, s, position))
                .filter(|_| !disabled)
                .map(|fading| fading.among(&fills))
        };
        let selects = !disabled && focus_stays_on_selected(r);
        let pages =
            !disabled && r.tab.interaction == Some(native_theme::TabInteraction::GtkNotebook);
        // Where a drag starts, and the slide, at once where the application
        // asks for less motion.
        let drag_start = drag::DragStart::of(r.timings.drag_threshold_px);
        let tab_slide =
            super::frame::Motion::drawn(r.timings.tab_slide).filter(|_| !cx.reduce_motion());
        // The line the bar stands on and, under `tab.layout` `QTabBar`, its
        // opening under a selected tab whose stroke has no bottom side
        // (`line::BarLine`, `line::Opening`), over the pages and in a bar
        // alone, whose line lies below the tabs gpui lays where the bar's
        // height times the scale is no whole number (kde-more.md K249: no
        // line under the selected tab in any kind, row 37 at 1.25).
        // A stroke gpui cannot draw as one colour: gpui-component's bar, as
        // for any look the theme states and gpui cannot draw.
        let Ok(bar_line) = line::BarLine::of(r, state, self.pages, cx) else {
            return self.fallback();
        };
        let Ok(separators) = separator::Separators::of(r, state, self.tabs.len()) else {
            return self.fallback();
        };
        let kit_line = bar_line.as_ref().and_then(line::KitLine::of);
        let qt_layout = r.tab.layout == Some(native_theme::TabLayout::QTabBar);
        let opening = match look.border_sides {
            Some([_, right, bottom, left]) if qt_layout && bottom <= px(0.) => {
                Some(line::Opening {
                    at: Rc::default(),
                    sides: [f32::from(left), f32::from(right)],
                    edge: look.border,
                    fill: look.active,
                })
            }
            _ => None,
        };
        let opening_at = opening.as_ref().map(|opening| opening.at.clone());
        // The tabs' height as stated, before gpui lays the bar on a device
        // pixel, as each tab's `stated_height` below: the line's rows follow
        // it (`line::painter`). A bar that wraps has rows of them.
        let stated_tabs = {
            let [top, _, edge, _] = look.border_sides.unwrap_or([look.border_width; 4]);
            match (look.padding_top, look.padding_bottom, font.line()) {
                (Some(above), Some(below), Some(line)) if !self.wrap => Some(
                    (f32::from(above) + f32::from(top) + line + f32::from(below) + f32::from(edge))
                        .max(f32::from(look.min_height)),
                ),
                _ => None,
            }
        };
        // Under `tab.layout` `QTabBar` and `GtkNotebook`, the scroll buttons
        // of a strip whose tabs do not fit (kde-more.md K815, K1000, K1001;
        // gnome-black-box.md GN-77).
        let scroll_buttons = (!self.wrap)
            .then(|| scroll::ButtonsLook::of(r, disabled))
            .flatten();
        // The tab's sides from its start edge: the left in a left-to-right
        // layout, the right in a right-to-left one.
        let (pad_left, pad_right) = if rtl {
            (look.padding_right_stated, look.padding_left_stated)
        } else {
            (look.padding_left_stated, look.padding_right_stated)
        };
        let side_padding = TAB_PADDING.to_pixels(window.rem_size());
        let scale = window.scale_factor();
        // Where the theme measures text as Qt does, a label is as wide as
        // Qt's natural width of its text (kde-more.md K257), where the
        // system's face of its font measures it so; else as gpui lays it out.
        #[cfg(all(
            feature = "system-fonts",
            any(target_os = "linux", target_os = "freebsd")
        ))]
        let natural = {
            let text = r.tab.label(state);
            let family = std::sync::Arc::<str>::from(font.family.as_ref());
            let size = f32::from(font.size);
            (r.typography.text_metrics == Some(native_theme::TextMetrics::QtFontMetrics)).then_some(
                move |label: &str| {
                    super::bounding::natural_width(
                        (&family, text.weight, text.style),
                        size,
                        label,
                        scale,
                    )
                },
            )
        };
        #[cfg(not(all(
            feature = "system-fonts",
            any(target_os = "linux", target_os = "freebsd")
        )))]
        let natural: Option<fn(&str) -> Option<f32>> = None;
        // Where the theme measures text as Qt does, a label's advance as Qt
        // lays it, on which Qt starts the pen of the text it centres across
        // the tab (kde-more.md K325).
        #[cfg(all(
            feature = "system-fonts",
            any(target_os = "linux", target_os = "freebsd")
        ))]
        let advance = {
            let text = r.tab.label(state);
            let family = std::sync::Arc::<str>::from(font.family.as_ref());
            let size = f32::from(font.size);
            (r.typography.text_metrics == Some(native_theme::TextMetrics::QtFontMetrics)).then_some(
                move |label: &str| {
                    super::bounding::advance((&family, text.weight, text.style), size, label)
                },
            )
        };
        #[cfg(not(all(
            feature = "system-fonts",
            any(target_os = "linux", target_os = "freebsd")
        )))]
        let advance: Option<fn(&str) -> Option<u32>> = None;
        let total = self.tabs.len();
        // Under `tab.layout` `GtkNotebook`, where the strip stands: once its
        // tabs overflow, whole tabs between a scroll button at each end
        // (gnome-black-box.md GN-77; `scroll::Paging`).
        let paging = scroll_buttons
            .as_ref()
            .filter(|buttons| buttons.at_both_ends())
            .map(|_| paging_state.clone());
        let paged = paging
            .as_ref()
            .map(|paging| *paging.read(cx))
            .filter(|now| now.shown);
        // The handle the strip lays its tabs under. While it shows whole
        // tabs in rows, one of its own, which nothing scrolls: a tab
        // revealed through `scroll` would move the rows.
        let laid = match paged {
            Some(_) => paged_handle.read(cx).clone(),
            None => scroll.clone(),
        };
        let selected = self.selected;
        let observer = self.observer.clone();
        let outward = look.outward_radius;
        let flare_line = flare_line(r, chosen, &look);
        let wrapped = self.wrap;
        // The selected tab's outer bounds, recorded while the frame is laid
        // out, for the flares painted after the tabs.
        let selected_bounds = Rc::new(Cell::new(None));
        let raise = raised::Raise::default();
        let line_mode = super::mnemonic::line_mode(cx);
        // A notebook's strip lays the tabs from the one it is held to, last
        // first where it is held at its trailing end (`scroll::Anchor`).
        let anchor = paged.map(|now| now.anchor);
        let from_end = anchor.is_some_and(scroll::Anchor::lays_back);
        let mut tabs: Vec<_> = self
            .tabs
            .into_iter()
            .enumerate()
            .filter(|(ix, _)| anchor.is_none_or(|anchor| anchor.lays(*ix)))
            .map(|(ix, tab)| {
                let written = written.get(ix).cloned().flatten();
                let on_click = self.on_click.clone();
                let scroll = scroll.clone();
                let number = numbers.get(ix).copied().unwrap_or(ix);
                let pressed = by_press.then(|| {
                    let moving = movable.then(|| moving.clone());
                    (moving, on_click.clone(), scroll.clone(), revealed.clone())
                });
                let is_selected = ix == selected;
                // A selected tab that curves out at its feet has no bottom edge,
                // so nothing is inset from its bottom side.
                let curves_out = is_selected && outward.is_some();
                let recorded = selected_bounds.clone();
                let line = lines.get(ix).copied().flatten();
                let label_box = super::underline::TextBox::default();
                let natural_width = natural.as_ref().and_then(|natural| natural(&tab.label));
                let qt_advance = advance.as_ref().and_then(|advance| advance(&tab.label));
                // The tab's border, as `edged` sets it and a selected tab that
                // curves out clears its bottom.
                let [top, right, edge, left] = look.border_sides.unwrap_or([look.border_width; 4]);
                let under = if curves_out { px(0.) } else { edge };
                let bottom = under;
                // A stated padding counts from the inner edge of the selected
                // tab's line, side by side, which every tab keeps room for
                // (`TabWidget`; kde-more.md K252), so a label stands where it
                // stands whichever tab is selected; an unstated one is `own`,
                // inside the outline. It is laid as a margin of the label.
                let less = |a: Pixels, b: Pixels| px(f32::from(a) - f32::from(b));
                let clear = |stated: Option<Pixels>, own: Pixels| stated.unwrap_or(own);
                // Where neither padding above nor below is stated and the theme
                // paints by Qt's raster engine (`layout.raster_rule`
                // `QtRaster`), the room is centred in the tab, as Qt centres the
                // text rect in it (kde-more.md K252, K259): the thinner of the
                // top and bottom lines is evened up to the thicker by the
                // label's margin. Elsewhere the label lies inside the lines, as
                // gpui-component's tab lays it.
                let unstated = look.raster_rule == Some(native_theme::RasterRule::QtRaster)
                    && look.padding_top.is_none()
                    && look.padding_bottom.is_none();
                let even = |thick: Pixels, thin: Pixels| {
                    if unstated && thick > thin {
                        less(thick, thin)
                    } else {
                        px(0.)
                    }
                };
                // The label's margins, top, right, bottom, left; the label's
                // room is the tab inside its lines and these.
                let margins = [
                    px(f32::from(clear(look.padding_top, px(0.))) + f32::from(even(edge, top))),
                    clear(pad_right, side_padding),
                    // The label stays where the bottom edge held it.
                    px(f32::from(clear(look.padding_bottom, px(0.)))
                        + f32::from(less(edge, under))
                        + f32::from(even(top, edge))),
                    clear(pad_left, side_padding),
                ];
                let [margin_top, margin_right, margin_bottom, margin_left] = margins;
                // The bottom margin laid: where the stated padding is no whole
                // number of device pixels, what makes the tab as high as stated,
                // its lines and its padding.
                let laid_bottom = match (look.padding_top, look.padding_bottom, font.line()) {
                    (Some(above), Some(below), Some(line)) => bottom_margin(
                        [(above, top), (below, edge)].map(|(a, b)| f32::from(a) + f32::from(b)),
                        line,
                        [top, margin_top, under].map(f32::from),
                        scale,
                    ),
                    _ => margin_bottom,
                };
                // The tab's height as stated, its paddings counted from its
                // edges and its label's line, at least its least height, before
                // gpui lays it on a device pixel: below 1 Qt's path takes its
                // foot from it (K440, K252; probe G1's 13.5 pt bar at 0.4 ends
                // inside a device row).
                let stated_height = match (look.padding_top, look.padding_bottom, font.line()) {
                    (Some(above), Some(below), Some(line)) => Some(px((f32::from(above)
                        + f32::from(top)
                        + line
                        + f32::from(below)
                        + f32::from(edge))
                    .max(f32::from(look.min_height)))),
                    _ => None,
                };
                let room = [
                    (top, margin_top),
                    (right, margin_right),
                    (under, margin_bottom),
                    (left, margin_left),
                ]
                .map(|(line, margin)| px(f32::from(line) + f32::from(margin)));
                // The room the label's line is centred in: the tab's least height
                // inside its lines and the label's margins, and the line's own
                // where that is more; told from the tab's top, whose device pixel
                // is whole where the top padding is not (kde-more.md K252: 3.5 at
                // 13.5 pt).
                let held = {
                    let least =
                        f32::from(look.min_height) - f32::from(room[0]) - f32::from(room[2]);
                    font.line()
                        .map_or(least, |line| 2.0 * f32::from(room[0]) + least.max(line))
                };
                // Where the theme states the label's baseline, how far below the
                // tab's top it stands (kde-more.md K259), and the tab's bounds
                // the label reads it from.
                let below_top = font
                    .centred
                    .map(|(line, baseline)| held.max(line) / 2.0 + baseline);
                let edge_of = TabEdge::default();
                let (own_parts, own_fading) = {
                    let position = crate::segment_position(ix, total);
                    let at = if is_selected { chosen } else { state };
                    (parts(at, position), fading(at, position))
                };
                // The selected tab's drawn box: this far inside its place's
                // sides, outside where negative (`tab.tab(SELECTED).margin`).
                let margin = super::frame::off_place::margin_of(
                    &r.tab.tab(
                        native_theme::TabQuery::new(chosen)
                            .position(crate::segment_position(ix, total)),
                    ),
                )
                .unwrap_or_default();
                BaseTab::new(number)
                    .relative()
                    .selected(is_selected)
                    .disabled(disabled)
                    .set_position(ix.saturating_add(1), total)
                    .accessibility_label(tab.label.clone())
                    .flex_none()
                    .when_some(look.min_width_stated, |tab, least| tab.min_w(least))
                    .min_h(look.min_height)
                    // Every tab keeps the outline's width, so a label sits where
                    // it sits whichever tab is selected; only the selected one's
                    // shows.
                    .map(|tab| super::edged(tab, look.border_width, look.border_sides))
                    .map(|tab| {
                        let edge = |width: Pixels| px(-f32::from(width));
                        let fill = |parts, fading: &Option<super::frame::Fading>| {
                            super::PartFrame::answering(("tab-fill", number), parts, "tab.tab")
                                .and_then(super::PartFrame::off_its_place)
                                .map(|frame| {
                                    frame
                                        .fading(fading.clone())
                                        .absolute()
                                        .top(edge(top))
                                        .left(edge(left))
                                        .right(edge(right))
                                        .bottom(edge(bottom))
                                })
                        };
                        if is_selected {
                            let [off_top, off_right, off_bottom, off_left] = margin;
                            let [top, right, bottom, left] = [
                                (top, off_top),
                                (right, off_right),
                                (bottom, off_bottom),
                                (left, off_left),
                            ]
                            .map(|(line, off)| px(f32::from(line) - off));
                            let frame = (!curves_out)
                                .then(|| selected_frame(r, chosen, look.radius))
                                .flatten();
                            let tab = match frame {
                                Some(frame) => tab.border_color(transparent_black()).child(
                                    frame
                                        .absolute()
                                        .top(edge(top))
                                        .left(edge(left))
                                        .right(edge(right))
                                        .bottom(edge(bottom)),
                                ),
                                // Below 1, as Breeze's Qt paints it (probe G1,
                                // K440), its foot's line on the bar's last row.
                                None if !curves_out && laid_as_qt(&look, scale) => {
                                    tab.border_color(transparent_black()).child(
                                        canvas(
                                            |_, _, _| {},
                                            move |bounds, (), window, _| {
                                                paint_qt_selected_tab(
                                                    bounds,
                                                    stated_height,
                                                    &look,
                                                    wrapped,
                                                    window,
                                                )
                                            },
                                        )
                                        .absolute()
                                        .top(edge(top))
                                        .left(edge(left))
                                        .right(edge(right))
                                        .bottom(edge(bottom)),
                                    )
                                }
                                // Behind the tab's parts: gpui draws a box's
                                // own border over its children, here the
                                // indicator (kde-more.md K249).
                                None => {
                                    let laid = |part: gpui::Div| {
                                        part.absolute()
                                            .top(edge(top))
                                            .left(edge(left))
                                            .right(edge(right))
                                            .bottom(edge(bottom))
                                    };
                                    let fill = fill_under_line(r, chosen, &look, curves_out);
                                    let outline = super::edged(
                                        laid(div()),
                                        look.border_width,
                                        look.border_sides,
                                    )
                                    .when(fill.is_none(), |outline| outline.bg(look.active))
                                    .border_color(look.border)
                                    .rounded_tl(look.radius)
                                    .rounded_tr(look.radius)
                                    .when(curves_out, |outline| outline.border_b(px(0.)));
                                    tab.border_color(transparent_black())
                                        .when(curves_out, |tab| tab.border_b(px(0.)))
                                        .children(fill.map(|fill| laid(div()).child(fill)))
                                        .child(outline)
                                }
                            };
                            tab.text_color(look.active_text)
                                .when(own_fading.is_some(), |tab| {
                                    tab.children(fill(&own_parts, &own_fading).ok())
                                })
                        } else {
                            match fill(&own_parts, &own_fading) {
                                Ok(fill) => tab
                                    .relative()
                                    .child(fill)
                                    .hover(move |style| style.text_color(look.hover_text)),
                                Err(_) => tab.bg(look.idle).hover(move |style| {
                                    style.bg(look.hover).text_color(look.hover_text)
                                }),
                            }
                            .text_color(look.idle_text)
                            .border_color(transparent_black())
                            // Over the tab's fill, under its parts.
                            .children(kit_line.clone().map(|line| {
                                line.part()
                                    .absolute()
                                    .top(edge(top))
                                    .left(edge(left))
                                    .right(edge(right))
                                    .bottom(edge(bottom))
                            }))
                        }
                    })
                    .when_some(
                        below_top.is_some().then(|| edge_of.clone()),
                        |tab, edge_of| {
                            tab.child(outer_edge(top, bottom, move |b, _, _| edge_of.set(Some(b))))
                        },
                    )
                    .child(
                        font.centred_text(held, scale)
                            .mt(margins[0])
                            .mr(margins[1])
                            .mb(laid_bottom)
                            .ml(margins[3])
                            .when_some(natural_width, |label, width| {
                                label.flex_none().w(px(width)).whitespace_nowrap()
                            })
                            .when_some(tab.selector.clone(), |label, selector| {
                                label.debug_selector(move || format!("{selector}-label"))
                            })
                            .map(|label| match (below_top, written) {
                                (Some(below_top), Some(written)) => {
                                    let text = OnQtRow::new(tab.label, edge_of, below_top)
                                        .centred_by(qt_advance);
                                    let shaped = text.shaped.clone();
                                    label.child(super::mnemonic::lined(
                                        &written,
                                        (text.into_any_element(), shaped, false),
                                        line_mode,
                                        super::mnemonic::LabelOwner::Tab,
                                    ))
                                }
                                (Some(below_top), None) => label.child(
                                    OnQtRow::new(tab.label, edge_of, below_top)
                                        .centred_by(qt_advance),
                                ),
                                (None, Some(written)) => {
                                    let text = gpui::StyledText::new(tab.label);
                                    let shaped = text.layout().clone();
                                    label.child(super::mnemonic::lined(
                                        &written,
                                        (text.into_any_element(), shaped, false),
                                        line_mode,
                                        super::mnemonic::LabelOwner::Tab,
                                    ))
                                }
                                (None, None) => label.child(tab.label),
                            })
                            .when(line.is_some(), |label| {
                                label.relative().child(super::underline::text_box(
                                    label_box.clone(),
                                    TAB_FOCUS_UNDERLINE_SELECTOR,
                                ))
                            }),
                    )
                    .when_some(line, |tab, line| {
                        let stated = stated_height
                            .zip(font.line())
                            .map(|(height, line)| [f32::from(height), line]);
                        tab.child(line.centred_painter(
                            label_box,
                            [top, right, under, left],
                            room,
                            stated,
                        ))
                    })
                    .when_some(look.indicator.filter(|_| is_selected), |tab, line| {
                        tab.relative()
                            .child(indicator(line, &look, bottom, |ink| ink))
                    })
                    .when_some(
                        (!is_selected)
                            .then(|| state_indicator(&look, bottom, disabled, ix))
                            .flatten(),
                        |tab, line| tab.group(TAB_GROUP).relative().child(line),
                    )
                    .children(
                        observer.as_ref().map(|o| {
                            part_bounds_above(Part::Tab(ix), o, look.border_width, bottom)
                        }),
                    )
                    // A selected tab, which nothing else of it follows the
                    // pointer on, is drawn anew as the pointer comes and goes.
                    .when_some(separators.as_ref(), |tab, lines| {
                        let recorder = lines.recorder(ix);
                        tab.when(is_selected, |tab| tab.hover(|style| style))
                            .child(outer_edge(look.border_width, bottom, recorder))
                    })
                    .children(observer.clone().map(|o| {
                        // Laid out inside the strip's clip, which the window's
                        // content mask holds while the tab is.
                        outer_edge(look.border_width, bottom, move |b, window, cx| {
                            let seen = b.intersect(&window.content_mask().bounds);
                            o(Part::TabSeen(ix), seen, window, cx);
                        })
                    }))
                    .when(curves_out, |tab| {
                        tab.child(outer_edge(look.border_width, px(0.), move |b, _, _| {
                            recorded.set(Some(super::frame::off_place::drawn_box(b, margin)));
                        }))
                    })
                    .children(
                        kit_line
                            .as_ref()
                            .filter(|_| is_selected)
                            .and_then(line::KitLine::open)
                            .map(|open| outer_edge(look.border_width, bottom, open)),
                    )
                    // Where the line opens under the selected tab, where it lies
                    // and the part of it the strip shows.
                    .when_some(opening_at.clone().filter(|_| is_selected), |tab, at| {
                        tab.child(outer_edge(
                            look.border_width,
                            bottom,
                            move |b, window, _| {
                                let b = super::frame::off_place::drawn_box(b, margin);
                                let seen = b.intersect(&window.content_mask().bounds);
                                at.set(Some((b, seen)));
                            },
                        ))
                    })
                    .when_some(on_click, |tab, on_click| {
                        tab.on_click(move |event, window, cx| {
                            // The press chose the tab.
                            if by_press && matches!(event, gpui::ClickEvent::Mouse(_)) {
                                return;
                            }
                            scroll.scroll_to_item(ix);
                            cx.notify(view);
                            on_click(&ix, window, cx)
                        })
                    })
                    // `QTabBar`'s left press: the tab current at the press
                    // (kde-more.md K976, K1175) and, in a movable bar, the
                    // press a drag may start from (`drag::follow`), in the
                    // capture phase: gpui-base's `Tab` ends the press's
                    // bubble. The handler is told once the press is
                    // through, the tab then focused where the press
                    // focuses it.
                    .when_some(pressed, |tab, (moving, on_click, scroll, revealed)| {
                        tab.capture_any_mouse_down(move |event, window, cx| {
                            if event.button != gpui::MouseButton::Left {
                                return;
                            }
                            if let Some(moving) = &moving {
                                let at = (f32::from(event.position.x), f32::from(event.position.y));
                                moving.update(cx, |moving, _| moving.press(ix, at));
                                cx.notify(view);
                            }
                            if let Some(on_click) = on_click.clone().filter(|_| !is_selected) {
                                scroll.scroll_to_item(ix);
                                revealed.update(cx, |revealed, _| *revealed = Some(ix));
                                cx.notify(view);
                                window.defer(cx, move |window, cx| on_click(&ix, window, cx));
                            }
                        })
                    })
                    // The tab drawn over the others keeps the pointer from
                    // those under it: no press chooses them and none is
                    // lit (K1175).
                    .when(moving.read(cx).on_top(ix), |tab| {
                        tab.block_mouse_except_scroll()
                    })
                    .when_some(tab.selector, |tab, selector| {
                        tab.debug_selector(|| selector)
                    })
                    // gpui-base's `Tab` focuses itself on a left press
                    // (gpui-base 0.12.0 `src/tabs.rs:196-207`); a right or a middle
                    // press moves no focus: a prevented default keeps it from the
                    // tab (gpui-pre 0.3.12 `src/elements/div.rs:2828-2840`), and
                    // lets the press reach an enclosing element's handler.
                    .on_mouse_down(gpui::MouseButton::Right, |_, window, _| {
                        window.prevent_default()
                    })
                    .on_mouse_down(gpui::MouseButton::Middle, |_, window, _| {
                        window.prevent_default()
                    })
                    // Under `QTabBar`'s rules a click gives the bar no focus, Tab
                    // and the application's call alone do (kde-more.md K1009): a
                    // default prevented in the capture phase keeps gpui-base's
                    // left press from focusing the tab (gpui-base `tabs.rs`,
                    // `Tab::render`), a bar that has the focus keeping it.
                    .when(focus_stays_on_selected(r) && focused.is_none(), |tab| {
                        tab.capture_any_mouse_down(|event, window, _| {
                            if event.button == gpui::MouseButton::Left {
                                window.prevent_default()
                            }
                        })
                    })
                    // While the tab has the focus (where the theme says keyboard
                    // only, a focus that followed a key, `focus_followed_key`): the
                    // theme's ring as a band of its width inside the tab, drawn
                    // over the tab's fills; the second ring, where the theme
                    // states one, a band of its width inward from the first, as
                    // `FocusRing::draw` lays it. Where the ring states its
                    // corners, they are its base line's, between the two bands,
                    // as `FocusRing::draw` reads them; else the first band takes
                    // the tab's corners and the second those less its width,
                    // floored at 0. The offset is the band's
                    // (`TabLook::ring_unmapped`).
                    .when_some(rings.get(ix).copied().flatten(), |tab, ring| {
                        let edges = [top, right, bottom, left].map(f32::from);
                        let top_radius = if is_selected {
                            f32::from(look.radius)
                        } else {
                            0.
                        };
                        let radii = [top_radius, top_radius, 0., 0.];
                        let bands = move |ring: super::FocusRing| {
                            let (_, wide) = ring.placed();
                            // How far its base line stands out from the tab.
                            let [_, out] = ring.out;
                            let base = out - ring.width;
                            let (radii, inner_radii) = match ring.corners {
                                Some(_) => {
                                    let base = ring.base_corners(radii);
                                    (base.map(|r| r + wide), base)
                                }
                                None => (
                                    radii.map(|r| (r + (base + wide)).max(0.)),
                                    radii.map(|r| (r + base).max(0.)),
                                ),
                            };
                            let outer = super::band(
                                edges,
                                [base + wide; 2],
                                Some(super::FOCUS_RING_SELECTOR),
                                &super::ring_band(radii, wide, ring.color),
                            );
                            let inner = ring.inner.map(|(color, width)| {
                                super::band(
                                    edges,
                                    [base; 2],
                                    Some(super::FOCUS_RING_INNER_SELECTOR),
                                    &super::ring_band(inner_radii, width, color),
                                )
                            });
                            [outer].into_iter().chain(inner)
                        };
                        tab.children(super::ring_stay::staying(ring, bands))
                    })
                    // Right to left, the last tab, the leftmost, takes the free
                    // space before it, so the strip runs from the right; once the
                    // tabs overflow the margin is none, and they scroll from the
                    // origin, as gpui-component's tab bar lays them out
                    // (tab/tab_bar.rs, `push_end`).
                    .when(push_end && total.checked_sub(1) == Some(ix), |tab| {
                        tab.ml_auto()
                    })
                    // Between a notebook's scroll buttons the tabs shown are
                    // widened to share the room their row leaves (GN-77).
                    .when(paged.is_some(), |tab| tab.flex_grow(1.0))
                    // The probe has no size: prepaint registers its focus handle
                    // whatever its size (gpui-pre 0.3.15
                    // `src/elements/div.rs:2417-2418`, gpui-fast 0.1.20
                    // `src/elements/div.rs:2446`), and a hitbox of no size holds
                    // no point (gpui-pre 0.3.15 `src/geometry.rs:1500-1505`,
                    // `Bounds::contains`), so a press at the tab's corner reaches
                    // the tab and focuses it.
                    .children(probes.get(ix).map(|probe| {
                        div()
                            .absolute()
                            .top_0()
                            .left_0()
                            .size(px(0.))
                            .track_focus(probe)
                    }))
                    .map(|tab| {
                        if movable {
                            drag::Placed::new(tab, (ix, total), &moving, now, cx).into_any_element()
                        } else {
                            tab.into_any_element()
                        }
                    })
                    // Over its neighbours, the one after it too.
                    .map(|tab| {
                        if is_selected && margin.iter().any(|side| *side < 0.0) {
                            raise.tab(tab).into_any_element()
                        } else {
                            tab
                        }
                    })
            })
            .collect();
        if from_end {
            tabs.reverse();
        }
        // Ids within the bar's own: the tabs within their row.
        let row = BaseTabs::new("tabs")
            .flex()
            .map(|row| {
                // Right to left, the tabs keep their order, so the list's
                // arrow keys step through them as gpui-base's `Tabs` does,
                // and lie from the right; a strip that scrolls spills past
                // its right edge where they overflow, which it scrolls to,
                // and wrapped rows each start at the right. A notebook's
                // strip held at its trailing end lays its tabs last first
                // from that end, its first row the tabs that fit back from
                // it, each in its place.
                if rtl != from_end {
                    row.flex_row_reverse()
                        .when(push_end && !from_end, |row| row.justify_flex_end())
                } else {
                    row.flex_row()
                }
            })
            .items_end()
            .flex_auto()
            .min_w_0()
            .map(|row| {
                if self.wrap {
                    row.flex_wrap()
                } else if let Some(now) = paged {
                    // Whole tabs only: the tabs that do not fit wrap to
                    // later rows, out of view under the first, which is as
                    // high as its tallest tab (`scroll::paging_probe`).
                    row.flex_wrap()
                        .overflow_hidden()
                        .when_some(now.line, |row, line| row.h(px(line)))
                } else if disabled {
                    row.overflow_x_hidden()
                } else {
                    row.overflow_x_scroll()
                }
            })
            .when(disabled, |row| {
                row.tab_stop(false)
                    .track_focus(&row_focus)
                    // No press focuses the row itself.
                    .capture_any_mouse_down(|_, window, _| window.prevent_default())
            })
            // Room for the end tabs' flares, inside the row's clip, as
            // gpui-component pads its Folder row (tab/tab_bar.rs:1139-1140).
            .when_some(outward, |row, r| row.pl(r).pr(r))
            .gap(look.gap)
            .debug_selector(|| TAB_STRIP_SELECTOR.into())
            .track_scroll(&laid)
            .children(tabs)
            .children(separators.map(|lines| lines.painter(selected, look.gap)))
            .child(raise.layer())
            .children(outward.map(|_| {
                let look = TabLook {
                    border: flare_line,
                    ..look
                };
                flares(selected_bounds, look)
            }));
        let wheel = selects.then(|| {
            let turned = window.use_keyed_state(format!("{}-wheel", self.id), cx, |_, _| 0.0_f32);
            wheel_chooses(
                total,
                selected,
                turned,
                self.on_click.clone(),
                scroll.clone(),
                view,
            )
            .absolute()
            .top_0()
            .left_0()
            .size_full()
        });
        // The scroll buttons and the probe that reads whether they stand:
        // under `tab.layout` `GtkNotebook` one at each end of a strip of
        // whole tabs, which run under them by 1, the bar's padding not laid
        // at their ends (GN-77; `line::BarLine::of` gives the notebook's
        // line and padding); else, where the tabs overflowed the strip at
        // its last layout, beside it at its trailing end.
        let (strip, overflow_probe) = match &scroll_buttons {
            Some(buttons) if buttons.at_both_ends() => {
                let probe = paging.zip(bar_line).map(|(paging, line)| {
                    let freed = buttons.freed(line.sides());
                    scroll::paging_probe(laid.clone(), total, rtl, freed, paging).into_any_element()
                });
                let strip = match paged {
                    Some(now) => {
                        let press = scroll::Press {
                            selected,
                            total,
                            current: current_tab.clone(),
                            count: tab_count.clone(),
                            on_click: self.on_click.clone(),
                            probes: probes.clone(),
                            paging: paging_state.clone(),
                            held: page_held.clone(),
                            view,
                        };
                        div()
                            .relative()
                            .flex()
                            .flex_row_dir(cx)
                            .flex_auto()
                            .min_w_0()
                            .self_stretch()
                            .items_end()
                            .px(px(buttons.under()))
                            .child(row)
                            .children(scroll::end_buttons(buttons, now, rtl, disabled, &press))
                            .into_any_element()
                    }
                    None => row.into_any_element(),
                };
                (strip, probe)
            }
            Some(buttons) => {
                let overflowed =
                    window.use_keyed_state(format!("{}-overflowed", self.id), cx, |_, _| false);
                let held =
                    window.use_keyed_state(format!("{}-scroll-held", self.id), cx, |_, _| {
                        None::<gpui::Task<()>>
                    });
                let shown = *overflowed.read(cx);
                let probe = scroll::overflow_probe(
                    scroll.clone(),
                    total,
                    rtl,
                    outward.map(f32::from),
                    shown.then(|| buttons.room()),
                    overflowed,
                );
                let stepped: Rc<dyn Fn(&mut App)> = Rc::new(move |cx: &mut App| cx.notify(view));
                let element = shown.then(|| {
                    scroll::buttons(buttons, &scroll, total, rtl, disabled, &held, stepped)
                });
                let strip = match element {
                    Some(buttons) => div()
                        .flex()
                        .flex_row_dir(cx)
                        .flex_auto()
                        .min_w_0()
                        .self_stretch()
                        .items_end()
                        .child(row)
                        .child(scroll::before_buttons())
                        .child(buttons)
                        .into_any_element(),
                    None => row.into_any_element(),
                };
                (strip, Some(probe.into_any_element()))
            }
            None => (row.into_any_element(), None),
        };
        let bar_line = bar_line.map(|line| {
            if paged.is_some() {
                line.without_sides()
            } else {
                line
            }
        });
        let by_hand = window
            .use_keyed_state(format!("{}-by-hand", self.id), cx, |_, _| {
                flare::ByHand::default()
            })
            .read(cx)
            .clone();
        let clearing = outward
            .filter(|_| !self.wrap && !disabled && paged.is_none() && dragged.is_none())
            .map(|room| flare::clearing(scroll.clone(), selected, room, by_hand));
        let width_check = width_probe(current, scroll.clone(), selected, total, self.wrap);
        if let Some((_, picture)) = picture {
            moving.update(cx, |moving, _| {
                if let Some(drag) = &mut moving.drag {
                    drag.line.get_or_insert(picture);
                }
            });
        }
        let follow = self.on_reorder.filter(|_| movable).map(|on_reorder| {
            drag::follow(drag::Follow {
                moving,
                start: drag_start,
                slide: tab_slide,
                rtl,
                on_reorder,
                view,
            })
        });
        let page_keys = pages.then(|| keys_page(probes.clone(), rtl, self.on_click.clone(), view));
        let round = (selects && self.pages.is_some())
            .then(|| window.use_keyed_state(format!("{}-round", self.id), cx, |_, _| false));
        let keys = selects.then(|| keys_select(probes, rtl, self.on_click, scroll, view, round));
        let line_painter =
            bar_line.map(|line| line::painter(line, stated_tabs, opening, kit_line, observer));
        div()
            .id(self.id)
            .relative()
            .flex_row_dir(cx)
            .when_some(keys, |bar, keys| bar.capture_key_down(keys))
            .when_some(page_keys, |bar, keys| bar.capture_key_down(keys))
            .children(wheel)
            .items_end()
            .bg(look.bar)
            .when_some(bar_line, |bar, bar_line| bar_line.lay(bar))
            .refine_style(&self.style)
            .debug_selector(|| "native-tab-bar".into())
            .children(line_painter)
            .child(strip)
            .children(
                self.suffix
                    .map(|suffix| div().flex_none().self_center().child(suffix)),
            )
            .children(overflow_probe)
            .children(clearing)
            .child(width_check)
            .children(follow)
            .into_any_element()
    }
}

/// The debug selector of the box laid over a focused tab's label, the
/// label's own, whose line the tab paints under it
/// ([`Underline`](super::underline::Underline), native-theme
/// `FocusKind::Underline`: kde-breeze's, kde-more.md K164).
pub(crate) const TAB_FOCUS_UNDERLINE_SELECTOR: &str = "native-tab-focus-underline";

/// The debug selector of the strip the tabs scroll in, the bar less its
/// scroll buttons and suffix.
pub(crate) const TAB_STRIP_SELECTOR: &str = "native-tab-strip";

// The scroll buttons under `tab.layout` `QTabBar` and `GtkNotebook`.
pub(super) mod scroll;

// The line the bar stands on.
pub(super) mod line;

// A movable bar's drag (`TabBar::on_reorder`).
mod drag;

// The room beside a revealed tab that curves out.
mod flare;

// The lines between the tabs.
mod separator;

// The page under the bar and its keys.
mod page;

// The selected tab painted over its neighbours.
mod raised;

pub use line::TabPages;
pub use page::TabPage;

/// What the keys do while a tab of the bar has the focus, before gpui-base's
/// `Tabs` takes them, under a theme whose focus stays on the selected tab
/// ([`focus_stays_on_selected`]): Left and Right make the next tab, the one
/// to the right of the focused one (to the left, right to left), the
/// selected one, by the application's `on_click`, and gpui-base then moves
/// the focus onto it; at either end they do nothing, and the focus does not
/// wrap round, which gpui-base's `Tabs` would do. So QTabBar does: Left
/// and Right, mirrored right to left, make the next enabled tab current,
/// stopping at the ends; Home and End do nothing (kde-more.md K231, K936),
/// and gpui-base's `Tabs` does not take them either. Without an `on_click` no tab can be selected, and the focus
/// stays. `probes` are the tabs' focus probes, in order.
///
/// Left and Right with Control do the same and, in a bar over its pages
/// (`round`, `QTabWidget`'s), Ctrl+Tab makes the next tab current and
/// Ctrl+Shift+Tab the previous, going round at the ends and the same right
/// to left, the focus staying on the bar (K936). Each is dispatched again as
/// the arrow it stands for, which gpui-base's `Tabs` moves the focus by, on
/// handles of its own; `round` is set while that arrow goes round.
fn keys_select(
    probes: Vec<gpui::FocusHandle>,
    rtl: bool,
    on_click: Option<TabClick>,
    scroll: ScrollHandle,
    view: gpui::EntityId,
    round: Option<gpui::Entity<bool>>,
) -> impl Fn(&gpui::KeyDownEvent, &mut Window, &mut App) + 'static {
    move |event, window, cx| {
        let modifiers = &event.keystroke.modifiers;
        let control_alone = gpui::Modifiers {
            control: true,
            ..gpui::Modifiers::default()
        };
        let arrow = match event.keystroke.key.as_str() {
            "left" if *modifiers == control_alone => Some(("left", None)),
            "right" if *modifiers == control_alone => Some(("right", None)),
            _ => round
                .as_ref()
                .zip(page::control_tab(&event.keystroke))
                .map(|(round, next)| {
                    let key = if next == rtl { "left" } else { "right" };
                    (key, Some(round.clone()))
                }),
        };
        if arrow.is_none() && modifiers.modified() {
            return;
        }
        let goes_round = round.as_ref().is_some_and(|round| *round.read(cx));
        let last = probes.len().saturating_sub(1);
        let beside = |focused: usize, next: bool| {
            if goes_round {
                page::beside(focused, probes.len(), next)
            } else if next {
                Some(focused.saturating_add(1).min(last))
            } else {
                Some(focused.saturating_sub(1))
            }
        };
        let to = |focused: usize| match event.keystroke.key.as_str() {
            "left" => beside(focused, rtl),
            "right" => beside(focused, !rtl),
            "home" | "end" => Some(focused),
            _ => None,
        };
        // The focused tab is the one whose probe alone is within the focus.
        let mut within = (0..probes.len()).filter(|&ix| {
            probes
                .get(ix)
                .is_some_and(|probe| probe.within_focused(window, cx))
        });
        let (Some(focused), None) = (within.next(), within.next()) else {
            return;
        };
        if let Some((key, round)) = arrow {
            cx.stop_propagation();
            if let Ok(keystroke) = gpui::Keystroke::parse(key) {
                window.defer(cx, move |window, cx| {
                    arrow_again(keystroke, round, window, cx)
                });
            }
            return;
        }
        let Some(target) = to(focused) else {
            return;
        };
        let Some(on_click) = on_click.as_ref().filter(|_| target != focused) else {
            cx.stop_propagation();
            return;
        };
        scroll.scroll_to_item(target);
        cx.notify(view);
        on_click(&target, window, cx);
    }
}

/// Dispatches the arrow `keystroke` to the focused tab, `round` set
/// meanwhile where one is given ([`keys_select`]); as a key event alone, as
/// `Window::dispatch_keystroke` would also type into a field.
fn arrow_again(
    keystroke: gpui::Keystroke,
    round: Option<gpui::Entity<bool>>,
    window: &mut Window,
    cx: &mut App,
) {
    if let Some(round) = &round {
        round.update(cx, |round, _| *round = true);
    }
    window.dispatch_event(
        gpui::PlatformInput::KeyDown(gpui::KeyDownEvent {
            keystroke,
            is_held: false,
            prefer_character_input: false,
        }),
        cx,
    );
    if let Some(round) = &round {
        round.update(cx, |round, _| *round = false);
    }
}

/// The tab a key makes current, with the focus on the bar's tab `from` of
/// `total`, under `tab.interaction` `GtkNotebook` (native-theme
/// `TabInteraction::GtkNotebook`, gnome-black-box.md GN-81e): Left and
/// Right the previous and the next tab, swapped right to left (`rtl`), and
/// Control with Page Up and Page Down the previous and the next in tab
/// order, in both directions, each going round at the ends; Home the first
/// tab and End the last. `None` for any other key, and for these with
/// other modifiers.
fn notebook_key(
    keystroke: &gpui::Keystroke,
    from: usize,
    total: usize,
    rtl: bool,
) -> Option<usize> {
    let first = usize::MIN;
    let last = total.checked_sub(1)?;
    let previous = match from.checked_sub(1) {
        Some(previous) if previous < last => previous,
        _ => last,
    };
    let next = match from.checked_add(1) {
        Some(next) if next <= last => next,
        _ => first,
    };
    let modifiers = &keystroke.modifiers;
    let plain = !modifiers.modified();
    let control = modifiers.control && !modifiers.alt && !modifiers.shift && !modifiers.platform;
    match keystroke.key.as_str() {
        "left" if plain => Some(if rtl { next } else { previous }),
        "right" if plain => Some(if rtl { previous } else { next }),
        "home" if plain => Some(first),
        "end" if plain => Some(last),
        "pageup" if control => Some(previous),
        "pagedown" if control => Some(next),
        _ => None,
    }
}

/// What the keys do while a tab of the bar has the focus, before
/// gpui-base's `Tabs` takes them, under `tab.interaction` `GtkNotebook`
/// ([`notebook_key`]): the key's tab is made current by the application's
/// `on_click` and given the focus, on its focus probe, as GTK's notebook
/// moves its current page with its focus tab (gnome-black-box.md GN-81e);
/// the strip follows it (`scroll::Paging::follow`). A key that names the
/// focused tab, or any of them without an `on_click`, changes nothing.
/// `probes` are the tabs' focus probes, in order.
fn keys_page(
    probes: Vec<gpui::FocusHandle>,
    rtl: bool,
    on_click: Option<TabClick>,
    view: gpui::EntityId,
) -> impl Fn(&gpui::KeyDownEvent, &mut Window, &mut App) + 'static {
    move |event, window, cx| {
        // The focused tab is the one whose probe alone is within the focus.
        let mut within = (0..probes.len()).filter(|&ix| {
            probes
                .get(ix)
                .is_some_and(|probe| probe.within_focused(window, cx))
        });
        let (Some(focused), None) = (within.next(), within.next()) else {
            return;
        };
        let Some(target) = notebook_key(&event.keystroke, focused, probes.len(), rtl) else {
            return;
        };
        cx.stop_propagation();
        let Some(on_click) = on_click.as_ref().filter(|_| target != focused) else {
            return;
        };
        if let Some(probe) = probes.get(target) {
            window.focus(probe, cx);
        }
        cx.notify(view);
        on_click(&target, window, cx);
    }
}

/// A box under the bar that takes the wheel turned over it, in the capture
/// phase of the wheel's dispatch, ahead of the strip, which scrolls after
/// it, under a theme whose focus stays on the selected tab
/// ([`focus_stays_on_selected`]), as QTabBar does (kde-more.md K937): a
/// notch of the wheel, [`NOTCH_LINES`](super::number_field::NOTCH_LINES) of
/// gpui's lines up or down, else sideways where it turns no way up or down
/// (taken by the sign gpui gives it, as up and down are), makes the tab
/// before the current one current by the application's `on_click` where it
/// turns up, the one after it where it turns down, stopping at the ends,
/// Control or not; parts of a notch add
/// up (`turned` keeps what is left of one); the strip scrolls to the tab
/// chosen. A touchpad's precise scroll chooses no tab: up or down it does
/// nothing, sideways the strip scrolls by it. Without an `on_click` no tab
/// is chosen, and the wheel does nothing. `selected` is the current tab of
/// `total`.
fn wheel_chooses(
    total: usize,
    selected: usize,
    turned: gpui::Entity<f32>,
    on_click: Option<TabClick>,
    scroll: ScrollHandle,
    view: gpui::EntityId,
) -> gpui::Canvas<gpui::Hitbox> {
    canvas(
        |bounds, window, _| window.insert_hitbox(bounds, gpui::HitboxBehavior::Normal),
        move |_, hitbox, window, _| {
            window.on_mouse_event(move |event: &gpui::ScrollEvent, phase, window, cx| {
                if phase != gpui::DispatchPhase::Capture || !hitbox.should_handle_scroll(window) {
                    return;
                }
                let lines = match event.delta {
                    gpui::ScrollDelta::Lines(delta) if delta.y == 0.0 => delta.x,
                    gpui::ScrollDelta::Lines(delta) => delta.y,
                    // A notch of GPUI Fast's Windows wheel set to a screen
                    // at a time (the number field's wheel).
                    #[cfg(feature = "gpui-fast")]
                    gpui::ScrollDelta::Pages(delta) if delta.y == 0.0 => {
                        delta.x * super::number_field::NOTCH_LINES
                    }
                    #[cfg(feature = "gpui-fast")]
                    gpui::ScrollDelta::Pages(delta) => delta.y * super::number_field::NOTCH_LINES,
                    gpui::ScrollDelta::Pixels(delta) => {
                        if delta.x == px(0.) {
                            cx.stop_propagation();
                        }
                        return;
                    }
                };
                cx.stop_propagation();
                let notches = lines / super::number_field::NOTCH_LINES;
                if !notches.is_finite() {
                    return;
                }
                let whole = turned.update(cx, |turned, _| {
                    *turned += notches;
                    let whole = turned.trunc();
                    *turned -= whole;
                    whole
                });
                let steps = whole.abs() as usize;
                let last = total.saturating_sub(1);
                let target = if whole > 0.0 {
                    selected.saturating_sub(steps)
                } else {
                    selected.saturating_add(steps).min(last)
                };
                let Some(on_click) = on_click.as_ref().filter(|_| target != selected) else {
                    return;
                };
                scroll.scroll_to_item(target);
                cx.notify(view);
                on_click(&target, window, cx);
            });
        },
    )
}

/// A tab's outer bounds, recorded while the frame is laid out, before its
/// label is.
type TabEdge = Rc<Cell<Option<Bounds<Pixels>>>>;

/// Where Qt starts the pen of a text of `advance` it centres across a box
/// at `box_x`, `width` wide (`native_theme::fonts::qt_centred_pen_x`, K325).
#[cfg(feature = "system-fonts")]
fn qt_centred_pen_x(box_x: f32, width: f32, advance: u32) -> Option<f32> {
    Some(native_theme::fonts::qt_centred_pen_x(box_x, width, advance))
}

/// None without the core's text measures (`system-fonts`), where no
/// advance is known either.
#[cfg(not(feature = "system-fonts"))]
fn qt_centred_pen_x(_: f32, _: f32, _: u32) -> Option<f32> {
    None
}

/// A tab's label whose baseline stands on the device row Qt puts it on
/// (kde-more.md K259): floor(D x (y + `below_top`) + 1/2), y the tab's top in
/// the window and D the scale, `below_top` half the room the line is centred
/// in and the label's `centre_baseline`. gpui puts a glyph's origin on the
/// nearest device row, halves up the page (gpui-pre 0.3.16 window.rs,
/// `paint_glyph`; gpui-fast 0.1.23 fast/glyphs.rs, `quantize_axis`), its
/// baseline where the line's ascent and descent centred in the line put it
/// (text_system/line.rs, `paint_line`); the label is laid by the whole
/// device pixels between the two rows. Where its advance as Qt lays it is
/// known ([`centred_by`](Self::centred_by)), the label starts across where Qt
/// starts the pen of a text it centres in the tab (K325), at that pen
/// itself: an element offset is laid on the nearest device pixel (gpui
/// 0.3.0 and gpui-fast 0.1.24 window.rs, `Window::layout_bounds`), so the
/// text is prepainted and painted in bounds of its own, not through one.
struct OnQtRow {
    text: gpui::StyledText,
    shaped: gpui::TextLayout,
    tab: TabEdge,
    below_top: f32,
    /// The label's advance as KDE's Qt lays it, in 1/64 logical px
    /// (`bounding::advance`), where it is known.
    advance: Option<u32>,
}

impl OnQtRow {
    fn new(label: SharedString, tab: TabEdge, below_top: f32) -> Self {
        let text = gpui::StyledText::new(label);
        Self {
            shaped: text.layout().clone(),
            text,
            tab,
            below_top,
            advance: None,
        }
    }

    /// The label whose advance as KDE's Qt lays it is `advance`, in 1/64
    /// logical px, started where Qt starts the pen of a text it centres
    /// across the tab: the core's `qt_centred_pen_x` in the tab's outer
    /// bounds, `box_x + trunc((W × 64 − advance) / 2) / 64` (kde-more.md
    /// K325, K350: a `QTabBar` tab among the 280 of 280 at scales 1, 1.25,
    /// 1.5 and 2), not at its box's left edge, which gpui lays on a device
    /// pixel; laid as gpui lays it where `None`.
    fn centred_by(mut self, advance: Option<u32>) -> Self {
        self.advance = advance;
        self
    }

    /// How far right of the left edge of `bounds`, where the label is laid,
    /// Qt starts its pen ([`centred_by`](Self::centred_by)); `None` where
    /// nothing records the tab or no advance is known.
    fn across(&self, bounds: Bounds<Pixels>) -> Option<f32> {
        let tab = self.tab.get()?;
        let pen = qt_centred_pen_x(
            f32::from(tab.left()),
            f32::from(tab.size.width),
            self.advance?,
        )?;
        Some(pen - f32::from(bounds.left())).filter(|x| x.is_finite() && *x != 0.0)
    }

    /// The device rows from where gpui would put the baseline of the label,
    /// laid in `bounds`, to Qt's row; `None` where nothing records the tab or
    /// the label has no line.
    fn shift(&self, bounds: Bounds<Pixels>, scale: f32) -> Option<f32> {
        let tab = self.tab.get()?;
        // Measured while the layout was computed, before any text is
        // prepainted.
        let line = self.shaped.line_layouts().first()?.clone();
        let gpui::LineLayout {
            ascent, descent, ..
        } = *line.unwrapped_layout;
        let [top, high, ascent, descent] =
            [bounds.top(), self.shaped.line_height(), ascent, descent].map(f32::from);
        let glyph = (top + (high - ascent - descent) / 2.0 + ascent) * scale;
        let whole = glyph.floor();
        let drawn = if glyph - whole > 0.5 {
            whole + 1.0
        } else {
            whole
        };
        let qt = ((f32::from(tab.top()) + self.below_top) * scale + 0.5).floor();
        Some(qt - drawn).filter(|rows| rows.is_finite() && *rows != 0.0)
    }
}

impl gpui::Element for OnQtRow {
    type RequestLayoutState = ();
    type PrepaintState = Bounds<Pixels>;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&gpui::GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (gpui::LayoutId, ()) {
        gpui::Element::request_layout(&mut self.text, None, None, window, cx)
    }

    fn prepaint(
        &mut self,
        _: Option<&gpui::GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Bounds<Pixels> {
        let scale = window.scale_factor();
        let rows = self.shift(bounds, scale).unwrap_or_default();
        let across = self.across(bounds).unwrap_or_default();
        let laid = Bounds {
            origin: point(
                px(f32::from(bounds.origin.x) + across),
                px(f32::from(bounds.origin.y) + rows / scale),
            ),
            size: bounds.size,
        };
        gpui::Element::prepaint(&mut self.text, None, None, laid, &mut (), window, cx);
        laid
    }

    fn paint(
        &mut self,
        _: Option<&gpui::GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        laid: &mut Bounds<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) {
        gpui::Element::paint(
            &mut self.text,
            None,
            None,
            *laid,
            &mut (),
            &mut (),
            window,
            cx,
        );
    }
}
