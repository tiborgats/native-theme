//! The carriers: the one `epaint::Shadow` each frame and style of the atlas holds, by which the
//! install plugin knows a frame's box in the shapes egui hands it and draws the part's own
//! shadows and sided lines there (the 0.8.3 spec, E10).
//!
//! `Frame::paint` writes a frame as the pair `Shape::Vec([shadow, box])`, and the box alone where
//! the shadow is `Shadow::NONE` (egui-0.38.0/src/containers/frame.rs, `Frame::paint`), so no
//! frame and no style of the atlas holds `NONE`. Where the theme states a part's layers, its
//! carrier is the list's first outset layer as egui holds one (`style::base::DropShadow`); where
//! it states nothing and egui's frame casts a shadow, egui's own; else a transparent one, whose
//! offset `[n, t]` names the part ([`Part`], from 1) and the compiled theme (0 to 3), and which
//! paints nothing: egui reads a frame's shadow nowhere but `Frame::paint`, so it adds no margin
//! and clips nothing. Each compiled theme keeps a table from carrier to part ([`Carriers`]); a
//! part whose carrier equals an earlier part's and whose layers, sided lines or line's path
//! ([`Entry::path`]) differ gets its blur raised by one until it is its own.

use native_theme::{
    PartStated, PartStyle, ResolvedTheme, ShadowLayer, Stroke, WidgetState, WindowState,
};

use super::Under;
use crate::pixels::FramePath;
use crate::{PanelSide, Surface};

/// A part whose shadows and sides the plugin draws for a frame that carries its carrier, by
/// its number from 1: ours, no platform's value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Part {
    /// `window.frame(normal)`: the base style's `window_shadow`, `Surface::Window` and
    /// `Surface::WindowTitleBar`.
    Window = 1,
    /// `menu.panel(NONE)`: the base style's `popup_shadow` and the `Role::Menu` cell's.
    Menu = 2,
    /// `combo_box.list(NONE)`: the `Role::ComboBoxList` cell's `popup_shadow`.
    ComboBoxList = 3,
    /// `tooltip.panel`: `Surface::Tooltip`.
    Tooltip = 4,
    /// `popover.panel`: `Surface::Popover`, and the base style's `popup_shadow` where the menu's
    /// panel states no shadows and the popover's does.
    Popover = 5,
    /// `dialog.panel`: `Surface::Dialog`.
    Dialog = 6,
    /// `card.container(NONE)`: `Surface::Card`.
    Card = 7,
    /// `sidebar.container(NONE)`: `Surface::Panel` left and right.
    Sidebar = 8,
    /// `toolbar.bar(NONE)`: `Surface::Panel` at the top.
    Toolbar = 9,
    /// `status_bar.bar`: `Surface::Panel` at the bottom.
    StatusBar = 10,
    /// `Surface::CentralPanel`, which no part of the model styles.
    CentralPanel = 11,
    /// `group_box.container(NONE)`: `Surface::GroupBox`.
    GroupBox = 12,
}

impl Part {
    /// The part whose frame a surface is.
    pub(crate) fn of_surface(surface: Surface) -> Self {
        match surface {
            Surface::Window | Surface::WindowTitleBar => Self::Window,
            Surface::Dialog => Self::Dialog,
            Surface::Popover => Self::Popover,
            Surface::Tooltip => Self::Tooltip,
            Surface::Card => Self::Card,
            Surface::Panel(PanelSide::Left | PanelSide::Right) => Self::Sidebar,
            Surface::Panel(PanelSide::Top) | Surface::ToolbarAtFoot => Self::Toolbar,
            Surface::Panel(PanelSide::Bottom) => Self::StatusBar,
            Surface::CentralPanel => Self::CentralPanel,
            Surface::GroupBox => Self::GroupBox,
        }
    }

    /// Whether the plugin draws the sided lines of `surface`'s frame (`style::frames`,
    /// `side_lines`): not a panel's, whose one line egui's panel draws from the side it faces
    /// (`style::frames::panel_like`; a bar's where its frame draws its stroke,
    /// `style::frames::lines_drawn`), and not the title bar's, which takes the window's fill
    /// alone.
    pub(crate) fn lines_drawn(surface: Surface) -> bool {
        matches!(
            surface,
            Surface::Window
                | Surface::Dialog
                | Surface::Popover
                | Surface::Tooltip
                | Surface::Card
                | Surface::GroupBox
        )
    }
}

/// Whether the plugin draws `part`'s stroke side by side in place of egui's one outline: a stroke
/// stated per side that `Stroke::prevailing` does not reduce, in an alignment the connector
/// knows, over corners it reads ([`super::corners_of`]). Straight where every corner between two
/// sides whose lines differ is square (`mapping::edge_shapes`, [`straight`]), else round the
/// corners ([`crate::part_box()`]).
pub(crate) fn sided(part: &PartStyle) -> bool {
    if !part.stated.contains(PartStated::STROKE) {
        return false;
    }
    if !matches!(part.stroke.prevailing(), Stroke::Complex(_)) {
        return false;
    }
    let [top, right, bottom, left] = crate::mapping::edge_strokes_of(part);
    [top, right, bottom, left].iter().any(Option::is_some) && super::corners_of(part).is_some()
}

/// Whether straight lines draw a [`sided`] `part`'s box: every corner between two sides whose
/// lines differ (a side with a line and one without differ) is square, its fill is one colour
/// and no corner is on the continuous curve.
fn straight(part: &PartStyle) -> bool {
    let [top, right, bottom, left] = crate::mapping::edge_strokes_of(part);
    let Some([tl, tr, br, bl]) = super::corners_of(part) else {
        return false;
    };
    let square = |a: Option<egui::Stroke>, b: Option<egui::Stroke>, r: f32| a == b || r == 0.0;
    sided(part)
        && !crate::part_box::curved_or_graded(part)
        && square(top, left, tl)
        && square(top, right, tr)
        && square(bottom, right, br)
        && square(bottom, left, bl)
}

/// What of `part` egui's one rectangle cannot hold, for the plugin to draw in the frame's place,
/// its lines only where the frame strokes the part's prevailing one (`stroked`) or leaves them to
/// the plugin (`lines`, a surface's [`sided`] ones); `None` where that leaves nothing
/// ([`crate::needs_part_box`]).
fn more_of(part: &PartStyle, lines: bool, stroked: bool) -> Option<PartStyle> {
    let drawn = match part.stroke.prevailing() {
        Stroke::Complex(_) => lines && sided(part),
        _ => stroked,
    };
    let part = crate::part_box::without(part, (false, !drawn));
    crate::needs_part_box(&part).then_some(part)
}

/// The parts of one theme the carriers draw, read once when the theme is compiled, and the
/// compiled theme's number, which the atlas sets ([`crate::atlas`]).
#[derive(Clone, Debug, Default)]
pub(crate) struct CarrierSource {
    /// The compiled theme's number, 0 to 3: the active light, the active dark, the inactive
    /// light and the inactive dark theme; a theme the atlas compiles once for both window states
    /// has the active one's.
    pub(crate) theme: i8,
    parts: Vec<(Part, PartStyle)>,
    /// Whether the theme states `layout.raster_rule` `QtRaster`, the one rule under which the
    /// plugin lays a carried frame's line on its part's path ([`Entry::path`]).
    qt_raster: bool,
}

impl CarrierSource {
    /// The parts of `r`.
    pub(crate) fn of(r: &ResolvedTheme) -> Self {
        let none = WidgetState::NONE;
        Self {
            theme: 0,
            qt_raster: r.layout.raster_rule == Some(native_theme::RasterRule::QtRaster),
            parts: vec![
                (Part::Window, r.window.frame(WindowState::default())),
                (Part::Menu, r.menu.panel(none)),
                (Part::ComboBoxList, r.combo_box.list(none)),
                (Part::Tooltip, r.tooltip.panel.clone()),
                (Part::Popover, r.popover.panel.clone()),
                (Part::Dialog, r.dialog.panel.clone()),
                (Part::Card, r.card.container(none)),
                (Part::GroupBox, r.group_box.container(none)),
                (Part::Sidebar, r.sidebar.container(none)),
                (Part::Toolbar, r.toolbar.bar(none)),
                (Part::StatusBar, r.status_bar.bar.clone()),
            ],
        }
    }

    /// A part's style; `None` for the central panel.
    pub(crate) fn part(&self, part: Part) -> Option<&PartStyle> {
        self.parts.iter().find(|(p, _)| *p == part).map(|(_, s)| s)
    }

    /// The part the base style's `popup_shadow` is: the menu's panel where it states its
    /// shadows, else the popover's where that does, else the menu's (`mapping::build`,
    /// `base_source`'s `popup_drop`).
    pub(crate) fn popup_part(&self) -> Part {
        let states = |part| {
            self.part(part)
                .is_some_and(|s| s.stated.contains(PartStated::SHADOWS))
        };
        if !states(Part::Menu) && states(Part::Popover) {
            Part::Popover
        } else {
            Part::Menu
        }
    }

    /// What the frame of the popup `part` is, the menu's panel or a drop-down's open list, draws
    /// of sides stated apart: `part`, its stroke, its corners and its fill each that of the first
    /// panel its cell's frame falls back through that gives one (`mapping::build`, `menu_frame`
    /// and `combo_box_list`; the fill the menu's at the last, which the base style's window fill
    /// is), its shadows those of `caster`, whose shadow the frame casts. `None` where no stroke
    /// of these panels is [`sided`].
    fn popup(&self, part: Part, caster: Part) -> Option<PartStyle> {
        let panels: &[Part] = match part {
            Part::ComboBoxList => &[Part::ComboBoxList, Part::Menu, Part::Popover],
            _ => &[Part::Menu, Part::Popover],
        };
        let first = |gives: fn(&PartStyle) -> bool| {
            panels
                .iter()
                .filter_map(|panel| self.part(*panel))
                .find(|style| gives(style))
        };
        let lined = first(sided)?;
        let cornered = first(|style| super::corners_of(style).is_some())?;
        let filled = [part, Part::Menu]
            .into_iter()
            .filter_map(|panel| self.part(panel))
            .find(|style| style.stated.contains(PartStated::FILL));
        let mut drawn = self.part(part)?.clone();
        drawn.stroke = lined.stroke.clone();
        drawn.corners = cornered.corners;
        drawn.stated |= PartStated::STROKE | PartStated::CORNERS;
        if let Some(filled) = filled {
            drawn.fill = filled.fill.clone();
            drawn.stated |= PartStated::FILL;
        }
        let caster = self.part(caster)?;
        drawn.shadows = caster.shadows.clone();
        drawn.stated =
            drawn.stated.difference(PartStated::SHADOWS) | (caster.stated & PartStated::SHADOWS);
        Some(drawn)
    }
}

/// What the plugin draws for a frame that carries a part's carrier.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Entry {
    /// The part's layers, where it states its shadows (an empty list where it states none):
    /// drawn in the carrier's place. `None` where it states none, and the carrier shows.
    pub(crate) layers: Option<Vec<ShadowLayer>>,
    /// The part, where the plugin draws of its box what egui's rectangle cannot hold
    /// ([`more_of`]): its sides' own lines, a linear gradient, its continuous corners.
    pub(crate) more: Option<PartStyle>,
    /// The fill of the frame the carrier was written for, which gives a transparent carrier's
    /// fade.
    pub(crate) fill: egui::Color32,
    /// The stroke of that frame, which gives the fade where its fill is transparent.
    pub(crate) stroke: egui::Stroke,
    /// The path the part's line lies on, its stated inset and corners, for that frame's stroke
    /// ([`FramePath::of`]): below scale 1 under `layout.raster_rule` `QtRaster` the plugin lays
    /// the frame's thin line on it (`pixels::thin_strokes`, audit 152). `None` where the frame
    /// draws no line or the part states no corners, and egui's path stays.
    pub(crate) path: Option<FramePath>,
}

impl Entry {
    /// Whether the plugin draws anything for it.
    pub(crate) fn draws(&self) -> bool {
        self.layers.is_some() || self.more.is_some()
    }

    /// Whether two parts draw the same, their layers, their boxes and the path of their line (the
    /// frame's fill and stroke only fade it).
    fn alike(&self, other: &Self) -> bool {
        self.layers == other.layers
            && match (&self.more, &other.more) {
                (Some(a), Some(b)) => crate::part_box::same_box(a, b),
                (None, None) => true,
                _ => false,
            }
            && self.path == other.path
    }
}

/// The transparent carrier of `part` in the compiled theme `theme`.
pub(crate) fn transparent(part: Part, theme: i8) -> egui::Shadow {
    egui::Shadow {
        offset: [part as i8, theme],
        blur: 0,
        spread: 0,
        color: egui::Color32::TRANSPARENT,
    }
}

/// Whether `shadow` is a transparent carrier or `Shadow::NONE`: a frame that casts nothing.
pub(crate) fn casts_none(shadow: egui::Shadow) -> bool {
    shadow == egui::Shadow::NONE
        || (shadow.color.a() == 0 && shadow.blur == 0 && shadow.spread == 0)
}

/// A carried part with whether it draws lines, and whether its carrier's entry lays its line on
/// its part's path ([`Carriers::shared`]).
#[cfg(test)]
pub(crate) type SharedMember = ((Part, bool), bool);

/// One compiled theme's carriers and what each draws.
#[derive(Clone, Debug, Default)]
pub(crate) struct Carriers {
    theme: i8,
    entries: Vec<(egui::Shadow, Entry)>,
    /// Each part's carrier for the shadow the style's code gave it, so a part carried twice
    /// keeps one.
    given: Vec<((Part, bool), egui::Shadow, egui::Shadow)>,
}

impl Carriers {
    /// An empty table of the compiled theme `theme`.
    pub(crate) fn new(theme: i8) -> Self {
        Self {
            theme,
            ..Self::default()
        }
    }

    /// The carrier of `part` in place of `shadow`, the one the style's code gave a frame filled
    /// with `fill` and outlined with `stroke`: `shadow` itself, a transparent carrier for
    /// `Shadow::NONE`, the blur raised where an earlier part has the same carrier and draws
    /// otherwise; recorded with what the plugin draws for it. `lines`: whether the frame is a
    /// surface's whose stroke the plugin draws side by side where the part is [`sided`]
    /// (`style::frames`), not a style's, whose popup that draws its sides has
    /// [`Self::carry_popup`]'s.
    pub(crate) fn carry(
        &mut self,
        src: &CarrierSource,
        carried: (Part, bool),
        shadow: egui::Shadow,
        frame: (egui::Color32, egui::Stroke),
    ) -> egui::Shadow {
        self.carry_as(src, (carried, src.part(carried.0)), shadow, frame)
    }

    /// [`Self::carry`] of a popup's cell whose frame leaves its sided lines to the plugin
    /// (`style::roles`, `popup_frame`): `part`'s panel as its frame draws it
    /// ([`CarrierSource::popup`]), casting `shadow`, `caster`'s. Beside the base style's carrier
    /// of the same part, which egui's outline goes with.
    pub(crate) fn carry_popup(
        &mut self,
        src: &CarrierSource,
        (part, caster): (Part, Part),
        shadow: egui::Shadow,
        frame: (egui::Color32, egui::Stroke),
    ) -> egui::Shadow {
        let style = src.popup(part, caster);
        self.carry_as(src, ((part, true), style.as_ref()), shadow, frame)
    }

    /// [`Self::carry`] of a part that is drawn as `style`.
    fn carry_as(
        &mut self,
        src: &CarrierSource,
        ((part, lines), style): ((Part, bool), Option<&PartStyle>),
        shadow: egui::Shadow,
        (fill, stroke): (egui::Color32, egui::Stroke),
    ) -> egui::Shadow {
        if let Some((_, _, carrier)) = self.given.iter().find(|((p, l), given, carrier)| {
            *p == part && *l == lines && (*given == shadow || *carrier == shadow)
        }) {
            return *carrier;
        }
        // A part that states outer layers and was given none has them gated off
        // (`layout.shadow_enabled` for the popups, `mapping::build::base_source`): nothing is
        // drawn for it.
        let layers = style
            .filter(|s| s.stated.contains(PartStated::SHADOWS))
            .map(|s| s.shadows.as_deref().map(<[_]>::to_vec).unwrap_or_default())
            .filter(|list| shadow != egui::Shadow::NONE || list.iter().all(|l| l.inset));
        let entry = Entry {
            layers,
            more: style.and_then(|s| more_of(s, lines, !stroke.is_empty())),
            fill,
            stroke,
            path: style
                .filter(|_| src.qt_raster && !stroke.is_empty())
                .and_then(|s| FramePath::of(s, stroke.width)),
        };
        let start = if shadow == egui::Shadow::NONE {
            transparent(part, self.theme)
        } else {
            shadow
        };
        let blurs = (start.blur..=u8::MAX).chain((0..start.blur).rev());
        let mut carrier = start;
        for blur in blurs {
            carrier.blur = blur;
            match self.entries.iter().find(|(c, _)| *c == carrier) {
                None => {
                    self.entries.push((carrier, entry));
                    break;
                }
                Some((_, e)) if e.alike(&entry) => break,
                Some(_) => {}
            }
        }
        self.given.push(((part, lines), shadow, carrier));
        carrier
    }

    /// Every carrier of this theme and what it draws.
    pub(crate) fn entries(&self) -> &[(egui::Shadow, Entry)] {
        &self.entries
    }

    /// The carries that start from one carrier, two or more, each group in the order carried
    /// ([`SharedMember`]):
    /// an earlier one's entry decides whether a later one's blur is raised ([`Self::carry`]).
    /// Each with whether its entry lays its line on its part's path ([`Entry::path`]).
    #[cfg(test)]
    pub(crate) fn shared(&self) -> Vec<Vec<SharedMember>> {
        let mut groups: Vec<(egui::Shadow, Vec<SharedMember>)> = Vec::new();
        for ((part, lines), given, carrier) in &self.given {
            let start = if *given == egui::Shadow::NONE {
                transparent(*part, self.theme)
            } else {
                *given
            };
            let path = self
                .entries
                .iter()
                .any(|(c, e)| c == carrier && e.path.is_some());
            let member = ((*part, *lines), path);
            match groups.iter_mut().find(|(s, _)| *s == start) {
                Some((_, members)) => members.push(member),
                None => groups.push((start, vec![member])),
            }
        }
        groups
            .into_iter()
            .map(|(_, members)| members)
            .filter(|members| members.len() > 1)
            .collect()
    }

    /// The carrier [`Self::carry`] owes `part` for `start`, the shadow cast or the part's
    /// transparent carrier: `start`, its blur one more for each entry made before the part's own
    /// that has the carrier reached and draws otherwise. `surface`: of a part that a style and a
    /// surface's frame both carry, the frame's.
    #[cfg(test)]
    pub(crate) fn raised(&self, part: Part, surface: bool, start: egui::Shadow) -> egui::Shadow {
        let none = transparent(part, self.theme);
        let mut carries = self.given.iter().filter(|((p, _), given, _)| {
            *p == part && (*given == start || (*given == egui::Shadow::NONE && none == start))
        });
        let own = if surface {
            carries.next_back()
        } else {
            carries.next()
        };
        let at =
            own.and_then(|(_, _, carrier)| self.entries.iter().position(|(c, _)| c == carrier));
        let Some((before, [(_, entry), ..])) = at.map(|at| self.entries.split_at(at)) else {
            return start;
        };
        let mut raised = start;
        for blur in start.blur..=u8::MAX {
            raised.blur = blur;
            if !before.iter().any(|(c, e)| *c == raised && !e.alike(entry)) {
                break;
            }
        }
        raised
    }
}

/// A part's corners as [`super::shadow_shape`] takes them, from the box egui painted: top left,
/// top right, bottom right, bottom left (`CornerRadius::PerCorner`'s order; epaint's struct
/// names them `nw`, `ne`, `se`, `sw`).
pub(crate) fn corners_of_box(radius: egui::CornerRadius) -> [f32; 4] {
    [radius.nw, radius.ne, radius.se, radius.sw].map(f32::from)
}

/// How far apart two places, in points, are one: a thousandth, far below a pixel and far above
/// the `f32` rounding of a move both rectangles of a pair took.
const PLACE: f32 = 1.0e-3;

/// The install plugin's output hook's part (the 0.8.3 spec, E10): every frame of `output` that
/// carries a carrier of the atlas, as `Frame::paint` writes it (`Shape::Vec([shadow, box])`, the
/// first the carrier's own rectangle for the second), is drawn as `[outer layers, box, inner
/// layers, sides]`, all faded as the pair is. The carrier is sought in the pass's theme (the
/// context's scheme and the pass's window state `active`), then in the same scheme's other window
/// state, then in the other scheme's two; the first that holds it draws. A pair no table holds
/// is left as it is.
///
/// Returns the index in `output.shapes` of each pair whose entry holds its part's path
/// ([`Entry::path`]), with that path, an entry that draws nothing included: the frame stays a
/// rectangle of the shape at that index, whose line `pixels::thin_strokes` lays on the path.
pub(crate) fn draw_carried(
    ctx: &egui::Context,
    atlas: &crate::ThemeAtlas,
    active: bool,
    output: &mut egui::FullOutput,
) -> Vec<(usize, FramePath)> {
    let theme = ctx.theme();
    let other = match theme {
        egui::Theme::Light => egui::Theme::Dark,
        egui::Theme::Dark => egui::Theme::Light,
    };
    let tables = [
        atlas.scheme_in(theme, active),
        atlas.scheme_in(theme, !active),
        atlas.scheme_in(other, active),
        atlas.scheme_in(other, !active),
    ];
    let options = ctx.tessellation_options(|o| *o);
    let feather = if options.feathering {
        options.feathering_size_in_pixels
    } else {
        0.0
    };
    let pixels_per_point = output.pixels_per_point;
    let on = crate::PixelGrid {
        pixels_per_point,
        options,
    };
    let raster = atlas.resolved(ctx).and_then(|r| r.layout.raster_rule);
    // A shape's clip may be unbounded; nothing beyond the viewport is seen.
    let screen = ctx.viewport_rect();
    let mut named = Vec::new();
    for (index, clipped) in output.shapes.iter_mut().enumerate() {
        let egui::Shape::Vec(pair) = &clipped.shape else {
            continue;
        };
        let [egui::Shape::Rect(carried), egui::Shape::Rect(frame)] = pair.as_slice() else {
            continue;
        };
        let found = tables
            .iter()
            .flat_map(|table| table.carriers.entries())
            .find_map(|(carrier, entry)| Some((entry, fade_of(*carrier, entry, carried, frame)?)));
        let Some((entry, fade)) = found else {
            continue;
        };
        if let Some(path) = entry.path {
            named.push((index, path));
        }
        if !entry.draws() {
            continue;
        }
        let under = Under {
            pixels_per_point,
            feather,
            // egui's tessellator ends a frame's fill at its stroke's inner edge
            cover: super::edge_cover(
                frame.fill,
                frame.stroke.width,
                frame.stroke,
                pixels_per_point,
            ),
            // the frame lies where its transform maps from, the clip where it maps to
            clip: (clipped.transform_after_tessellation.inverse())
                .mul_rect(clipped.clip_rect.intersect(screen)),
        };
        let how = (fade, on, raster);
        clipped.shape = egui::Shape::Vec(drawn(entry, carried, frame, how, under));
    }
    named
}

/// The opacity a pair was painted at, where `carried` is `carrier`'s rectangle for `frame`: the
/// carrier's alpha against its own where it has one, else the frame's fill's against the one the
/// carrier was written for, else its stroke's, else 1. `None` where it is not the carrier's.
fn fade_of(
    carrier: egui::Shadow,
    entry: &Entry,
    carried: &egui::epaint::RectShape,
    frame: &egui::epaint::RectShape,
) -> Option<f32> {
    let own = carrier.as_shape(frame.rect, frame.corner_radius);
    let near =
        |a: egui::Pos2, b: egui::Pos2| (a.x - b.x).abs() <= PLACE && (a.y - b.y).abs() <= PLACE;
    let placed = near(own.rect.min, carried.rect.min)
        && near(own.rect.max, carried.rect.max)
        && own.blur_width == carried.blur_width
        && own.corner_radius == carried.corner_radius;
    if !placed {
        return None;
    }
    let ratio = |now: u8, was: u8| (f32::from(now) / f32::from(was)).clamp(0.0, 1.0);
    if carrier.color.a() == 0 {
        if carried.fill.a() != 0 {
            return None;
        }
        let fade = if entry.fill.a() > 0 {
            ratio(frame.fill.a(), entry.fill.a())
        } else if entry.stroke.color.a() > 0 && frame.stroke.width > 0.0 {
            ratio(frame.stroke.color.a(), entry.stroke.color.a())
        } else {
            1.0
        };
        return Some(fade);
    }
    let fade = ratio(carried.fill.a(), carrier.color.a());
    let want = carrier.color.gamma_multiply(fade);
    let close = want
        .to_array()
        .iter()
        .zip(carried.fill.to_array())
        .all(|(a, b)| a.abs_diff(b) <= 1);
    close.then_some(fade)
}

/// `frame` on `rect`, its box as drawn, with its fill ending under the lines of `part`, which
/// are drawn side by side over it, where their stroke says ([`crate::fill_insets_of`]), each
/// corner's radius less by the wider of the two sides it joins. Where the lines are drawn in whole
/// pixels ([`crate::mapping::edge_shapes`]), at so many per point as `whole`, the fill ends under
/// them as they are drawn.
pub(super) fn within_sides(
    frame: &egui::epaint::RectShape,
    rect: egui::Rect,
    part: &PartStyle,
    whole: Option<f32>,
) -> egui::epaint::RectShape {
    let insets = match whole {
        Some(pixels_per_point) => crate::mapping::fill_insets_on(part, pixels_per_point),
        None => crate::mapping::fill_insets_of(part),
    };
    let mut frame = frame.clone();
    if insets == [0.0; 4] {
        return frame;
    }
    let [top, right, bottom, left] = insets;
    // in from the rectangle as the tessellator would have rounded it
    frame.round_to_pixels = Some(false);
    frame.rect = egui::Rect::from_min_max(
        egui::pos2(rect.left() + left, rect.top() + top),
        egui::pos2(rect.right() - right, rect.bottom() - bottom),
    );
    let less = |radius: u8, a: f32, b: f32| (f32::from(radius) - a.max(b)).max(0.0).round() as u8;
    let radius = &mut frame.corner_radius;
    radius.nw = less(radius.nw, top, left);
    radius.ne = less(radius.ne, top, right);
    radius.sw = less(radius.sw, bottom, left);
    radius.se = less(radius.se, bottom, right);
    frame
}

/// The shapes of a carried frame: the part's outer layers in the carrier's place (the carrier
/// itself where the part states none), the box, its inner layers and its sides, ours faded by
/// `fade`; the layers on the box's rectangle as the tessellator rounds it. Where straight lines
/// draw the sides ([`straight`]), they follow the theme's `raster` rule
/// ([`crate::mapping::edge_shapes`]); else the box is [`crate::part_box()`]'s, its lines under the
/// inner layers, but for a fill or a line the application gave the frame in the theme's place.
fn drawn(
    entry: &Entry,
    carried: &egui::epaint::RectShape,
    frame: &egui::epaint::RectShape,
    (fade, on, raster): (f32, crate::PixelGrid, Option<native_theme::RasterRule>),
    under: Under,
) -> Vec<egui::Shape> {
    use egui::emath::GuiRounding as _;
    let rect = if frame
        .round_to_pixels
        .unwrap_or(on.options.round_rects_to_pixels)
    {
        frame.rect.round_to_pixels(under.pixels_per_point)
    } else {
        frame.rect
    };
    // the layers on the curve the box is drawn on
    let corners = match &entry.more {
        Some(part) => crate::shadow_corners(frame.corner_radius, part),
        None => (
            corners_of_box(frame.corner_radius),
            native_theme::CornerCurve::Circular,
        ),
    };
    let faded = |mut shape: egui::Shape| {
        if fade < 1.0 {
            egui::epaint::shape_transform::adjust_colors(&mut shape, move |c| {
                *c = c.gamma_multiply(fade);
            });
        }
        shape
    };
    let mut shapes = Vec::new();
    match &entry.layers {
        Some(layers) => shapes.push(faded(super::shadow_shape_on(
            rect, corners, layers, false, under,
        ))),
        None => shapes.push(egui::Shape::Rect(carried.clone())),
    }
    let (lined, boxed) = match &entry.more {
        Some(part) if straight(part) => (Some(part), None),
        Some(part) => (None, Some(part)),
        None => (None, None),
    };
    let own = boxed.and_then(|part| {
        use crate::part_box::{near, without};
        let other_fill = !near(frame.fill, entry.fill.gamma_multiply(fade));
        let other_line = frame.stroke.width != entry.stroke.width
            || !near(frame.stroke.color, entry.stroke.color.gamma_multiply(fade));
        crate::part_box(frame, &without(part, (other_fill, other_line)), on, fade)
    });
    shapes.push(match (own, lined) {
        (Some(own), _) => own,
        (None, Some(part)) => {
            let whole = (raster != Some(native_theme::RasterRule::QtRaster))
                .then_some(under.pixels_per_point);
            egui::Shape::Rect(within_sides(frame, rect, part, whole))
        }
        (None, None) => egui::Shape::Rect(frame.clone()),
    });
    if let Some(layers) = &entry.layers {
        let (inside, corners) = match &entry.more {
            Some(part) => super::inside_line(rect, corners, part),
            None => super::within_line(rect, corners, [frame.stroke.width; 4]),
        };
        shapes.push(faded(super::shadow_shape_on(
            inside, corners, layers, true, under,
        )));
    }
    if let Some(part) = lined {
        shapes.extend(
            crate::mapping::edge_shapes(frame.rect, part, (under.pixels_per_point, raster))
                .into_iter()
                .map(faded),
        );
    }
    shapes.retain(|shape| !matches!(shape, egui::Shape::Noop));
    shapes
}
