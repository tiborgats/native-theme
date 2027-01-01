//! The line a [`TabBar`](super::TabBar) stands on: under `tab.layout`
//! `QTabBar` (native-theme `TabLayout::QTabBar`), the bottom side of
//! `tab.bar`'s stroke, the bar alone or over its pages, framed or in
//! document mode (kde-more.md K249, K440, K813, K814, K1008); under
//! `GtkNotebook` (native-theme `TabLayout::GtkNotebook`) the same stroke's
//! bottom side across the whole bar, taking no room (gnome-black-box.md
//! GN-46, GN-78); under no stated layout the same side too, open under the
//! selected tab, and where `tab.bar` states no stroke gpui-component's own
//! where the bar stands alone: [`TabPages`], [`BarLine`], [`rows`] and [`painter`].

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gpui::{App, Bounds, Hsla, IntoElement, Pixels, Styled, Window, canvas, point, px, size};
use gpui_component::ActiveTheme as _;
use native_theme::{ResolvedTheme, TabLayout, TabQuery, TabVariant, WidgetState};

use crate::widgets::colour_at;
use crate::widgets::dim::Dim;
use crate::widgets::frame::round_half_toward_zero;
use crate::widgets::{Part, PartBounds};

/// A tab bar over its pages, as a `QTabWidget` holds its `QTabBar`
/// ([`TabBar::over_pages`](super::TabBar::over_pages)). Without it a bar
/// stands alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum TabPages {
    /// The pages in a frame (`documentMode` off, `TabVariant::Standard`):
    /// under `tab.layout` `QTabBar` the bar's line is as thick as
    /// `tab.bar`'s stroke states at its bottom, in logical px, in the row
    /// under the tabs, from the bar's leading padding on (kde-more.md K813,
    /// K814: 1 logical px, the first tab and the line 1 in).
    Framed,
    /// The pages with no frame (`documentMode` on, `TabVariant::Document`):
    /// under `tab.layout` `QTabBar` the bar's line is one device pixel at
    /// every scale on the bar's last device row, below its tabs, from the
    /// bar's leading edge to its end (kde-more.md K813, K814, K1008).
    Document,
}

/// gpui-component's line under its `TabBar`: `border_b_1`, 1 px, in its
/// `border` token over the bar's whole box, laid before the tabs
/// (gpui-component tab/tab_bar.rs, `RenderOnce for TabBar`, the
/// `border-b` child of the `Tab` and `Underline` variants).
const KIT_LINE: f32 = 1.0;

/// How far past a device row's top a bar's edge still counts as on it: a
/// float's slack, as an edge such as 31 × 0.9 does not come out whole in
/// `f32`.
const GRID_SLACK: f32 = 1.0e-3;

/// How a bar's line lies on the device grid.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Rows {
    /// Qt's aliased line at the bar's bottom edge, a pen 1.001 wide
    /// (kde-more.md K440, K1008: `lines (-1, h)-(w, h)`): the device row
    /// whose centre lies in the half-open pixel above the edge, the row the
    /// edge lies in or, where the edge is on a row's top, the one above it;
    /// drawn where that row is inside the bar's device rows, which end at
    /// its edge rounded to the device grid. A bar alone, K249 and K440: row
    /// 29 at 1, 37 at 1.25 and 59 at 2 for a bar 30 high; document mode,
    /// K813 and K1008: rows 30 at 1, 38 at 1.25, 61 at 2 and 27 at 0.9 for a
    /// bar 31 high, none at 0.75, where the line's row 23 lies past the
    /// bar's device rows, its edge at 23.25.
    LastDeviceRow,
    /// A band this many logical px thick on the bar's bottom, each device
    /// row it covers in part blended by the part it covers (framed, K813:
    /// 1 device px at 1, 2 at 2, two blended rows at 1.25; K1008: one
    /// blended row at 0.9, rows 22 and 23 blended at 0.75).
    Band(f32),
    /// gpui-component's [`KIT_LINE`], a bottom border of the bar's box as
    /// gpui lays it: as many device rows as gpui rounds a stroke to, at
    /// least one (gpui `round_stroke_to_device_pixel`).
    Kit,
    /// The theme's own stroke this many logical px thick, laid as
    /// gpui-component's.
    Border(f32),
}

/// The rows a line laid as `rows` covers on a bar whose bottom edge lies at
/// `bottom` in the window, at `scale`: its top and bottom in logical px;
/// `None` where none is drawn.
pub(crate) fn rows(rows: Rows, bottom: f32, scale: f32) -> Option<(f32, f32)> {
    if !(scale.is_finite() && scale > 0.0 && bottom.is_finite()) {
        return None;
    }
    let border = |width: f32| {
        let device = round_half_toward_zero(width * scale).max(1.0);
        (bottom - device / scale, bottom)
    };
    match rows {
        Rows::Band(width) => (width > 0.0).then_some((bottom - width, bottom)),
        Rows::Kit => Some(border(KIT_LINE)),
        Rows::Border(width) => (width > 0.0).then(|| border(width)),
        Rows::LastDeviceRow => {
            let edge = bottom * scale;
            let row = (edge - GRID_SLACK).ceil() - 1.0;
            (row < edge.round()).then_some((row / scale, (row + 1.0) / scale))
        }
    }
}

/// The device rows a band from `top` to `bottom` in logical px covers at
/// `scale`, each with the part of it covered: the alpha the band's colour
/// is drawn with there ([`Rows::Band`]).
pub(crate) fn band_rows(top: f32, bottom: f32, scale: f32) -> Vec<(f32, f32)> {
    let (top, bottom) = (top * scale, bottom * scale);
    if !(top.is_finite() && bottom.is_finite() && bottom > top) {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut row = (top + GRID_SLACK).floor();
    while row < bottom - GRID_SLACK {
        let covered = bottom.min(row + 1.0) - top.max(row);
        if covered > GRID_SLACK {
            out.push((row, covered.min(1.0)));
        }
        row += 1.0;
    }
    out
}

/// The line a bar stands on, and the room it keeps for it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct BarLine {
    /// Its colour: `tab.bar`'s stroke at its bottom, or gpui-component's
    /// `border` token.
    color: Hsla,
    rows: Rows,
    /// The room the bar keeps under its tabs for the line: over its pages
    /// the stroke's width, the bar as high as its tabs and the line
    /// (kde-more.md K249); none alone, the line on the tabs' last row.
    below: f32,
    /// The bar's padding, top, right, bottom, left, laid where stated over
    /// its pages (K814: the first tab 1 in framed, at the edge in document
    /// mode); none alone, whose first tab stands at its edge (K249).
    padding: [Option<f32>; 4],
    /// Whether its rows follow the bar's height as stated, as Qt's do
    /// ([`painter`]); gpui-component's follow the bar as gpui lays it.
    qt: bool,
    /// Whether it runs from the bar's leading padding to its trailing one,
    /// as Qt's does (K814), or across the whole bar, as GTK's notebook's
    /// does, beside the tabs too (GN-46).
    inset: bool,
}

impl BarLine {
    /// The line of a bar at `state`, alone (`pages` `None`) or over its
    /// pages. Under `tab.layout` `QTabBar`: `tab.bar`'s stroke at its
    /// bottom, read for the pages' variant (`TabVariant::Document` in
    /// document mode, else `Standard`), laid as [`TabPages`] says, alone on
    /// the bar's last device row; `None` where `tab.bar` draws no line at
    /// its bottom. Under `GtkNotebook`, alone or not, [`Self::notebook`].
    /// Under no stated layout the same side too, alone or over the pages,
    /// under every tab but the selected one ([`KitLine`]: WinUI's
    /// `BottomBorderLine`); where `tab.bar` states no stroke,
    /// gpui-component's own ([`KIT_LINE`]) alone, `None` where the selected
    /// tab curves out at its feet (`tab.active_outward_corner_radius`), as
    /// its `Folder` variant, whose tab does, has none; and `None` over its
    /// pages, where what parts the bar from them is the application's.
    ///
    /// # Errors
    ///
    /// [`Unmapped`](crate::Unmapped) where `tab.bar`'s stroke is a paint
    /// gpui cannot draw as one colour.
    pub(super) fn of(
        r: &ResolvedTheme,
        state: WidgetState,
        pages: Option<TabPages>,
        cx: &App,
    ) -> crate::Mapped<Option<Self>> {
        if r.tab.layout == Some(TabLayout::GtkNotebook) {
            return Self::notebook(r, state).map(Some);
        }
        let variant = match pages {
            Some(TabPages::Document) => TabVariant::Document,
            Some(TabPages::Framed) | None => TabVariant::Standard,
        };
        let bar = Dim::of(r).part(state, |s| r.tab.bar(TabQuery::new(s).variant(variant)));
        let stated = crate::stroke_sides(&bar, "tab.bar(NONE).stroke")?;
        let qt = r.tab.layout == Some(TabLayout::QTabBar);
        let Some([_, _, bottom, _]) = stated else {
            let curves_out = r.tab.active_outward_corner_radius.is_some_and(|r| r > 0.0);
            let kits = !qt && pages.is_none() && !curves_out;
            return Ok(kits.then(|| {
                let color = colour_at(cx.theme().border, Dim::of(r).at(state));
                Self::across(color, Rows::Kit)
            }));
        };
        let Some((color, width)) = bottom.filter(|(_, width)| width.is_finite()) else {
            return Ok(None);
        };
        if !qt {
            return Ok(Some(Self::across(color, Rows::Border(width))));
        }
        Ok(Some(match pages {
            None => Self {
                color,
                rows: Rows::LastDeviceRow,
                below: 0.0,
                padding: [None; 4],
                qt: true,
                inset: true,
            },
            Some(TabPages::Document) => Self {
                color,
                rows: Rows::LastDeviceRow,
                below: width,
                padding: crate::padding_of(&bar),
                qt: true,
                inset: true,
            },
            Some(TabPages::Framed) => Self {
                color,
                rows: Rows::Band(width),
                below: width,
                padding: crate::padding_of(&bar),
                qt: true,
                inset: true,
            },
        }))
    }

    /// The line of a bar under no stated layout, in `color` on `rows`: across
    /// the bar's whole box, taking no room.
    fn across(color: Hsla, rows: Rows) -> Self {
        Self {
            color,
            rows,
            below: 0.0,
            padding: [None; 4],
            qt: false,
            inset: true,
        }
    }

    /// The line of a bar at `state` under `tab.layout` `GtkNotebook`
    /// (native-theme `TabLayout::GtkNotebook`): the bottom side of
    /// `tab.bar`'s stroke, a band as thick as it states on the bar's last
    /// rows, across the whole bar, under the tabs, which stand over it and
    /// cover it where they are filled, so it takes no room; the bar's
    /// padding laid where stated, the tabs from it (gnome-black-box.md
    /// GN-46, GN-78, GN-80). Where `tab.bar` states no line at its bottom
    /// none is drawn, and the padding is still laid. Over its pages as
    /// alone: the scroll buttons' reach 1 past a framed bar's end has no
    /// part here.
    ///
    /// # Errors
    ///
    /// [`Unmapped`](crate::Unmapped) where `tab.bar`'s stroke is a paint
    /// gpui cannot draw as one colour.
    fn notebook(r: &ResolvedTheme, state: WidgetState) -> crate::Mapped<Self> {
        let bar = Dim::of(r).part(state, |s| r.tab.bar(TabQuery::new(s)));
        let bottom = crate::stroke_sides(&bar, "tab.bar(NONE).stroke")?
            .and_then(|[_, _, bottom, _]| bottom)
            .filter(|(_, width)| width.is_finite() && *width > 0.0);
        let (color, width) = match bottom {
            Some((color, width)) => (color, width),
            None => (gpui::transparent_black(), 0.0),
        };
        Ok(Self {
            color,
            rows: Rows::Band(width),
            below: 0.0,
            padding: crate::padding_of(&bar),
            qt: false,
            inset: false,
        })
    }

    /// The line with no padding laid at the bar's sides: under
    /// `GtkNotebook` an end that has a scroll button lays none
    /// (gnome-black-box.md GN-77).
    pub(super) fn without_sides(self) -> Self {
        let [top, _, bottom, _] = self.padding;
        Self {
            padding: [top, None, bottom, None],
            ..self
        }
    }

    /// The padding laid at the bar's two sides together.
    pub(super) fn sides(&self) -> f32 {
        let [_, right, _, left] = self.padding;
        [right, left].into_iter().flatten().sum()
    }

    /// `bar` with the room the line keeps: the bar's padding where laid,
    /// and the line's room under the tabs added to its bottom padding.
    pub(super) fn lay<E: Styled>(&self, bar: E) -> E {
        let [top, right, bottom, left] = self.padding;
        let bar = match top {
            Some(top) => bar.pt(px(top)),
            None => bar,
        };
        let bar = match right {
            Some(right) => bar.pr(px(right)),
            None => bar,
        };
        let bar = match left {
            Some(left) => bar.pl(px(left)),
            None => bar,
        };
        match bottom {
            Some(bottom) => bar.pb(px(bottom + self.below)),
            None => bar.pb(px(self.below)),
        }
    }
}

/// Where the selected tab lies and the part of it the strip shows, its
/// bounds and the strip's clip of them, once the frame is laid out.
pub(super) type SelectedAt = Rc<Cell<Option<(Bounds<Pixels>, Bounds<Pixels>)>>>;

/// The line's opening under a selected tab whose stroke has no bottom
/// side, over its pages (`TabWidget`) or in a bar alone whose line lies
/// below the tab as gpui lays it (kde-more.md K249: no line under the
/// selected tab in any kind, the line open from the tab's second to its
/// last but one column, the tab's fill running on into the page and its
/// side lines going down to the line).
#[derive(Clone)]
pub(super) struct Opening {
    pub(super) at: SelectedAt,
    /// The tab's left and right line widths.
    pub(super) sides: [f32; 2],
    /// The tab's line colour.
    pub(super) edge: Hsla,
    /// The tab's fill.
    pub(super) fill: Hsla,
}

impl Opening {
    /// Under the selected tab, from its bottom to the bottom of the line
    /// laid at `line`, as far as the strip shows the tab: its side lines
    /// and its fill between them.
    fn paint(&self, line: Bounds<Pixels>, window: &mut Window) {
        let Some((tab, seen)) = self.at.get() else {
            return;
        };
        let f = f32::from;
        let [left, right] = self.sides;
        let (top, bottom) = (f(tab.bottom()), f(line.bottom()));
        if bottom <= top {
            return;
        }
        let shown = (
            f(seen.left()).max(f(line.left())),
            f(seen.right()).min(f(line.right())),
        );
        let mut band = |from: f32, to: f32, colour: Hsla| {
            let (from, to) = (from.max(shown.0), to.min(shown.1));
            if to > from {
                window.paint_quad(gpui::fill(
                    Bounds::new(
                        point(px(from), px(top)),
                        size(px(to - from), px(bottom - top)),
                    ),
                    colour,
                ));
            }
        };
        let (start, end) = (f(tab.left()), f(tab.right()));
        band(start, start + left, self.edge);
        band(end - right, end, self.edge);
        band(start + left, end - right, self.fill);
    }
}

/// gpui-component's line under its tabs' fills: that toolkit's own resting
/// tab is clear, so its line shows under it, where a theme's fill, laid
/// after the line, would cover it. The line then leaves out the resting tabs
/// and each draws its part over its fill ([`KitLine::part`]); the selected
/// one covers it, as gpui-component's. A theme's own line under no stated
/// layout lies alike, and is left out under the selected tab
/// ([`KitLine::open`]), whose fill may be translucent.
#[derive(Clone)]
pub(super) struct KitLine {
    color: Hsla,
    /// Whether it is the theme's own.
    stated: bool,
    /// The line, once the frame is laid out.
    drawn: Rc<Cell<Option<Bounds<Pixels>>>>,
    /// Where the tabs draw it, from and to in the window.
    tabs: Rc<RefCell<Vec<(f32, f32)>>>,
}

impl KitLine {
    /// Of `line`; `None` for a theme's own under a stated layout, which its
    /// tabs cover.
    pub(super) fn of(line: &BarLine) -> Option<Self> {
        let stated = match line.rows {
            Rows::Kit => false,
            Rows::Border(_) => true,
            Rows::LastDeviceRow | Rows::Band(_) => return None,
        };
        Some(Self {
            color: line.color,
            stated,
            drawn: Rc::default(),
            tabs: Rc::default(),
        })
    }

    /// The part of the line on the tab at `tab`, as far as the strip shows
    /// it, which the line then leaves out; `None` where it does not cross it.
    fn take(&self, tab: Bounds<Pixels>, window: &Window) -> Option<Bounds<Pixels>> {
        let seen = tab.intersect(&window.content_mask().bounds);
        let part = self.drawn.get()?.intersect(&seen);
        let some = part.size.width > px(0.) && part.size.height > px(0.);
        some.then(|| {
            let ends = (f32::from(part.left()), f32::from(part.right()));
            self.tabs.borrow_mut().push(ends);
            part
        })
    }

    /// What opens a theme's own line under the selected tab, told its outer
    /// bounds; `None` for gpui-component's.
    pub(super) fn open(
        &self,
    ) -> Option<impl FnOnce(Bounds<Pixels>, &mut Window, &mut App) + use<>> {
        let line = self.stated.then(|| self.clone())?;
        Some(
            move |tab: Bounds<Pixels>, window: &mut Window, _: &mut App| {
                line.take(tab, window);
            },
        )
    }

    /// The line over a resting tab, laid over the tab's outer box after its
    /// fill: as far as the strip shows the tab, and only where the line
    /// crosses it, not in the upper rows of a bar that wraps.
    pub(super) fn part(self) -> gpui::Canvas<Option<Bounds<Pixels>>> {
        let color = self.color;
        canvas(
            move |bounds, window, _| self.take(bounds, window),
            move |_, part, window, _| {
                if let Some(part) = part {
                    window.paint_quad(gpui::fill(part, color));
                }
            },
        )
    }

    /// `line` without the parts its tabs draw.
    fn rest(&self, line: Bounds<Pixels>) -> Vec<Bounds<Pixels>> {
        let mut tabs = self.tabs.borrow().clone();
        tabs.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut from = f32::from(line.left());
        let end = f32::from(line.right());
        let mut out = Vec::new();
        for (left, right) in tabs.into_iter().chain([(end, end)]) {
            if left > from {
                out.push(Bounds::new(
                    point(px(from), line.top()),
                    size(px(left - from), line.size.height),
                ));
            }
            from = from.max(right);
        }
        out
    }
}

/// The line `line` over a bar's box, laid before the bar's tabs so that
/// they cover it, but for the parts `kit`'s resting tabs draw, on its rows
/// ([`rows`]), from the bar's leading padding to its trailing one where the bar lays them (K814: the framed line from
/// x 1), across the whole bar under `GtkNotebook` (GN-46), the opening
/// under the selected tab cut into it where `opening`
/// says; `observer` is told its bounds as [`Part::TabBarLine`], of no height
/// at the bar's bottom where none is drawn.
///
/// `tabs` is its tabs' height as stated, before gpui lays the bar on a
/// device pixel: Qt's line follows the bar's height as laid out in logical
/// px, its bottom inside a device row where that height times the scale is
/// no whole number (K249: row 37 at 1.25 for a bar 30 high; K1008: none at
/// 0.75 for a bar 31 high), as the selected tab's foot below 1 does
/// (`paint_qt_selected_tab`). The bar's bottom is then its top and that
/// height with the line's room and its stated padding; where that is a
/// device pixel or more from the bottom gpui lays it at, as in a bar that
/// wraps or a caller sizes, the bottom gpui lays it at.
pub(super) fn painter(
    line: BarLine,
    tabs: Option<f32>,
    opening: Option<Opening>,
    kit: Option<KitLine>,
    observer: Option<PartBounds>,
) -> impl IntoElement {
    let laid_kit = kit.clone();
    canvas(
        move |bounds, window, cx| {
            let scale = window.scale_factor();
            let laid = f32::from(bounds.bottom());
            let [top, right, bottom, left] = line.padding;
            let padded: f32 = [top, bottom].into_iter().flatten().sum();
            let stated = tabs
                .filter(|_| line.qt)
                .map(|tabs| f32::from(bounds.top()) + padded + tabs + line.below);
            let bottom = match stated {
                Some(stated) if scale > 0.0 && (stated - laid).abs() * scale < 1.0 => stated,
                _ => laid,
            };
            let from = match left.filter(|_| line.inset) {
                Some(left) => f32::from(bounds.left()) + left,
                None => f32::from(bounds.left()),
            };
            let to = match right.filter(|_| line.inset) {
                Some(right) => f32::from(bounds.right()) - right,
                None => f32::from(bounds.right()),
            };
            let width = (to - from).max(0.0);
            let drawn = rows(line.rows, bottom, scale).map(|(top, bottom)| {
                Bounds::new(point(px(from), px(top)), size(px(width), px(bottom - top)))
            });
            if let Some(observer) = &observer {
                let told = drawn.unwrap_or_else(|| {
                    Bounds::new(point(px(from), px(laid)), size(px(width), px(0.)))
                });
                observer(Part::TabBarLine, told, window, cx);
            }
            if let Some(kit) = &laid_kit {
                kit.drawn.set(drawn);
                kit.tabs.borrow_mut().clear();
            }
            drawn
        },
        move |_, drawn, window, _| {
            let Some(drawn) = drawn else {
                return;
            };
            match line.rows {
                Rows::Band(_) => {
                    let scale = window.scale_factor();
                    let (top, bottom) = (f32::from(drawn.top()), f32::from(drawn.bottom()));
                    for (row, covered) in band_rows(top, bottom, scale) {
                        window.paint_quad(gpui::fill(
                            Bounds::new(
                                point(drawn.left(), px(row / scale)),
                                size(drawn.size.width, px(1.0 / scale)),
                            ),
                            line.color.opacity(covered),
                        ));
                    }
                }
                Rows::LastDeviceRow | Rows::Kit | Rows::Border(_) => {
                    let parts = match &kit {
                        Some(kit) => kit.rest(drawn),
                        None => vec![drawn],
                    };
                    for part in parts {
                        window.paint_quad(gpui::fill(part, line.color));
                    }
                }
            }
            if let Some(opening) = &opening {
                opening.paint(drawn, window);
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}
