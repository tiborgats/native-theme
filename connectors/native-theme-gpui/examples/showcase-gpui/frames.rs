//! What G1 draws (0.8.3 spec, the gpui part, G1), on the Overlays page:
//! `widgets::PartFrame` round four of the theme's parts, their shadows,
//! fills, lines and corners as stated, and `widgets::Mark` for each mark
//! the theme shapes.

use gpui::{AnyElement, App, Div, Entity, Window, div, prelude::*, px};
use native_theme::{
    IconStated, IconStyle, MarkShape, PartStated, PartStyle, ResolvedTheme, ShadowLayer, Stroke,
    StrokeAlign, TextStyle, WidgetState,
};
use native_theme_gpui::widgets::{FrameParts, Mark, PartFrame, hosted_tooltip};
use native_theme_gpui::{fill_of, stroke_color_of, stroke_width_of, text_color_of};

use crate::info::{
    InfoExt as _, InfoRegistry, WidgetInfo, edge_claim, icon_color_of, stated_claim,
};
use crate::support::{NativeStyled as _, h_row, metric, resolved, with_gap};

/// A part the section frames: its home in the model, and where its fill,
/// its line's colour and its shadows stand.
struct Framed {
    id: &'static str,
    home: &'static str,
    fill: &'static str,
    line: &'static str,
    shadows: &'static str,
}

/// The parts framed: a push button, which answers the pointer, and three
/// panels, each with the shadows its theme states.
const FRAMED: [Framed; 4] = [
    Framed {
        id: "overlays-frame-button",
        home: "button.body",
        fill: "button.body(NONE).fill",
        line: "button.body(NONE).stroke",
        shadows: "button.body(NONE).shadows",
    },
    Framed {
        id: "overlays-frame-popover",
        home: "popover.panel",
        fill: "popover.panel.fill",
        line: "popover.panel.stroke",
        shadows: "popover.panel.shadows",
    },
    Framed {
        id: "overlays-frame-card",
        home: "card.container",
        fill: "card.container(NONE).fill",
        line: "card.container(NONE).stroke",
        shadows: "card.container(NONE).shadows",
    },
    Framed {
        id: "overlays-frame-tooltip",
        home: "tooltip.panel",
        fill: "tooltip.panel.fill",
        line: "tooltip.panel.stroke",
        shadows: "tooltip.panel.shadows",
    },
];

/// The part `framed` names in `r`, at rest.
fn part_of(r: &ResolvedTheme, framed: &Framed) -> PartStyle {
    match framed.home {
        "button.body" => r.button.body(WidgetState::NONE),
        "popover.panel" => r.popover.panel.clone(),
        "card.container" => r.card.container(WidgetState::NONE),
        _ => r.tooltip.panel.clone(),
    }
}

/// The text on the part at `home`, whose colour the home's name is drawn
/// in: the tooltip's panel may be dark in a light window. `None` for the
/// card, whose text is the window's.
fn text_on(r: &ResolvedTheme, home: &str) -> Option<TextStyle> {
    match home {
        "button.body" => Some(r.button.label(WidgetState::NONE)),
        "popover.panel" => Some(r.popover.text.clone()),
        "tooltip.panel" => Some(r.tooltip.text.clone()),
        _ => None,
    }
}

/// The frames, then the marks, each reporting what it reads.
pub(crate) fn part_frames(ui: &Entity<InfoRegistry>, cx: &App) -> Div {
    let Some(r) = resolved(cx) else {
        return div().child(
            div()
                .child("No native theme installed: a part frame draws a theme's part")
                .info(
                    ui,
                    "overlays-frames-none",
                    WidgetInfo::new("PartFrame").instance(
                        "drawn by",
                        "nothing: widgets::PartFrame and widgets::Mark draw a theme's parts and marks, and none is installed",
                    ),
                ),
        );
    };
    let gap = metric(cx, native_theme_gpui::geometry::widget_gap);
    let margin = metric(cx, native_theme_gpui::geometry::container_margin);
    let frames = FRAMED
        .iter()
        .map(|framed| frame(ui, cx, r, framed, gap, margin));
    let marks = marks(r);
    let unshaped = marks.is_empty();
    let marks = marks.into_iter().map(|(id, name, mark, info)| {
        div()
            .child(match mark {
                Some(mark) => mark.into_any_element(),
                None => div().child(name).into_any_element(),
            })
            .debug_selector(move || id.into())
            .info(ui, id, info.config("gap", gap_text(gap)))
    });
    with_gap(div().flex().flex_col(), gap)
        .child(with_gap(h_row(cx), gap).children(frames))
        .child(
            with_gap(h_row(cx), gap)
                .children(marks)
                .when(unshaped, |row| {
                    row.child(
                        div()
                            .child("The theme shapes no marks, so none is drawn")
                            .debug_selector(|| "overlays-marks-none".into())
                            .info(
                                ui,
                                "overlays-marks-none",
                                WidgetInfo::new("Mark").instance(
                                    "drawn by",
                                    "nothing: the theme shapes no marks.check, marks.mixed or marks.arrow; the toolkit's own glyphs stay",
                                ),
                            ),
                    )
                }),
        )
}

/// The gap between the frames and between the marks, as their infos name
/// it.
fn gap_text(gap: Option<gpui::Pixels>) -> String {
    match gap {
        Some(gap) => format!("layout.widget_gap: {gap} apart"),
        None => "layout.widget_gap: unstated, none".to_string(),
    }
}

/// What [`sized`] reads of the part at `home`, as its info names it.
fn size_text(home: &str, part: &PartStyle, margin: Option<gpui::Pixels>) -> String {
    let px_or_none = |v: Option<f32>| match v {
        Some(v) => format!("{v} px"),
        None => "unstated, none".to_string(),
    };
    let side = |v: Option<f32>| match (v, margin) {
        (None, Some(margin)) => format!("unstated, layout.container_margin's {margin}"),
        (v, _) => px_or_none(v),
    };
    let [top, right, bottom, left] = native_theme_gpui::padding_of(part).map(side);
    let [width, height] = part.min_size.map(px_or_none);
    format!(
        "{home}.padding: top {top}, right {right}, bottom {bottom}, left {left}; {home}.min_size: width {width}, height {height}; the frame as large as its home's name within them"
    )
}

/// `element` padded by `part`'s padding, a side it leaves unstated by
/// `margin`, and at least its minimum size, each where the theme states it.
fn sized<E: Styled + FluentBuilder>(
    element: E,
    part: &PartStyle,
    margin: Option<gpui::Pixels>,
) -> E {
    let [top, right, bottom, left] =
        native_theme_gpui::padding_of(part).map(|side| side.or(margin.map(f32::from)));
    // A dimension's `Option` says whether it is stated.
    let [width, height] = part.min_size;
    element
        .when_some(top, |e, v| e.pt(px(v)))
        .when_some(right, |e, v| e.pr(px(v)))
        .when_some(bottom, |e, v| e.pb(px(v)))
        .when_some(left, |e, v| e.pl(px(v)))
        .when_some(width, |e, v| e.min_w(px(v)))
        .when_some(height, |e, v| e.min_h(px(v)))
}

/// `framed`'s part in a frame round its home's name, padded and at least as
/// large as the part states, a panel an application fills by `margin`, the
/// theme's `layout.container_margin`, on a side it leaves unstated, `gap`
/// from the next; or, where the frame cannot draw it, the home and the read
/// that failed.
fn frame(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    r: &ResolvedTheme,
    framed: &Framed,
    gap: Option<gpui::Pixels>,
    margin: Option<gpui::Pixels>,
) -> impl IntoElement {
    let part = part_of(r, framed);
    let margin = margin.filter(|_| matches!(framed.home, "popover.panel" | "card.container"));
    let made = if framed.home == "button.body" {
        let parts = FrameParts::of(WidgetState::NONE, |state| r.button.body(state));
        PartFrame::answering(framed.id, &parts, framed.home)
    } else {
        PartFrame::new(&part, framed.home)
    };
    let info = frame_info(framed, &part, made.as_ref().err().map(|u| u.to_string()))
        .config("gap", gap_text(gap))
        .config("size", size_text(framed.home, &part, margin));
    let info = match made {
        Ok(_) => colour_claims(info, r, framed.home),
        Err(_) => info,
    };
    let element = match made {
        Ok(frame) => {
            let color = text_on(r, framed.home).and_then(|text| text_color_of(&text));
            let name = div()
                .when_some(color, |e, color| e.text_color(color))
                .child(framed.home);
            sized(frame, &part, margin)
                .padding_dir(cx)
                .child(name)
                .into_any_element()
        }
        Err(unmapped) => div()
            .child(format!("{}: {unmapped}", framed.home))
            .into_any_element(),
    };
    let element = if framed.home == "tooltip.panel" {
        Tipped(element).into_any_element()
    } else {
        element
    };
    let id = framed.id;
    div()
        .debug_selector(move || id.into())
        .child(element)
        .info(ui, id, info)
}

/// An element with a tooltip of the window's host.
#[derive(IntoElement)]
struct Tipped(AnyElement);

impl RenderOnce for Tipped {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        hosted_tooltip(
            div().id("tipped").child(self.0),
            "A tooltip drawn by widgets::Tooltip",
            window,
            cx,
        )
    }
}

/// What the frame of `part` reads, `unmapped` the read that failed where
/// it cannot draw it.
fn frame_info(framed: &Framed, part: &PartStyle, unmapped: Option<String>) -> WidgetInfo {
    let info = WidgetInfo::new("PartFrame").variant(framed.home);
    if let Some(unmapped) = unmapped {
        return info.instance(
            "drawn by",
            format!("nothing: widgets::PartFrame cannot draw {} ({unmapped}); beside a round corner, a side of a line of one width on all four is drawn in its own colour where the left and the right side, or the top and the bottom one, share theirs, and other sides are drawn as the prevailing line (Stroke::prevailing) where it reduces to one, and are Unmapped where it does not (0.8.3 spec, the gpui part, G1, The lines)", framed.home),
        );
    }
    let info = if part.stated.contains(PartStated::FILL) {
        info
    } else {
        info.config("fill", format!("{}: unstated, none painted", framed.fill))
    };
    let info = match (&part.stroke, part.stated.contains(PartStated::STROKE)) {
        (Stroke::Uniform { width, align, .. }, true) => info.config(
            "line",
            format!("{}: {width} px {}", framed.line, align_name(*align)),
        ),
        (Stroke::Complex(sides), true) => info.config(
            "line",
            format!(
                "{}: a side each, {}, one quad per side (L28)",
                framed.line,
                align_name(sides.align)
            ),
        ),
        _ => info.config("line", format!("{}: none drawn", framed.line)),
    };
    let layers: &[ShadowLayer] = part.shadows.as_deref().unwrap_or_default();
    let info = if part.stated.contains(PartStated::SHADOWS) {
        info.config(
            "shadows",
            format!(
                "{}: {}; outside the part each device pixel the blurred shape's mean, as a mesh of quads cut out of the box (widgets::PartFrame)",
                framed.shadows,
                layers_text(layers)
            ),
        )
    } else {
        info.config(
            "shadows",
            format!("{}: unstated, none painted", framed.shadows),
        )
    };
    let info = if framed.home == "button.body" {
        info.config(
            "looks",
            "button.body(NONE), (HOVER) and (PRESSED), picked while painting, the colours mixed over the new look's transition",
        )
    } else {
        info
    };
    let info = info.instance(
        "drawn by",
        "widgets::PartFrame: outer shadows, fill, line, inner shadows, from the back to the front",
    );
    if framed.home == "tooltip.panel" {
        info.instance(
            "hover",
            "a widgets::Tooltip by widgets::hosted_tooltip: a PartFrame of tooltip.panel, its text tooltip.text, after timings.tooltip_show_ms, or after tooltip_reshow_delay_ms less than tooltip_reshow_ms after the last one was shown, or closed where tooltip_reshow_from is Closed; in over tooltip.panel.transition, out over tooltip.exit_transition, tooltip_linger_ms after the pointer has left and tooltip_hide_ms after it was shown at the latest",
        )
    } else {
        info
    }
}

/// `info` with the fill and the line colour the frame of the part at `home`
/// paints, each where the theme states it.
fn colour_claims(info: WidgetInfo, r: &ResolvedTheme, home: &str) -> WidgetInfo {
    match home {
        "button.body" => info
            .colors(stated_claim(
                "fill",
                "button.body(NONE).fill",
                fill_of(&r.button.body(WidgetState::NONE), "button.body(NONE).fill"),
                "showcase",
            ))
            .colors(edge_claim(
                "line",
                "button.body(NONE).stroke.color",
                stroke_color_of(&r.button.body(WidgetState::NONE)),
                stroke_width_of(&r.button.body(WidgetState::NONE)),
                "showcase",
            ))
            .colors(stated_claim(
                "text",
                "button.label(NONE).color",
                text_color_of(&r.button.label(WidgetState::NONE)),
                "showcase",
            )),
        "popover.panel" => info
            .colors(stated_claim(
                "fill",
                "popover.panel.fill",
                fill_of(&r.popover.panel, "popover.panel.fill"),
                "showcase",
            ))
            .colors(edge_claim(
                "line",
                "popover.panel.stroke.color",
                stroke_color_of(&r.popover.panel),
                stroke_width_of(&r.popover.panel),
                "showcase",
            ))
            .colors(stated_claim(
                "text",
                "popover.text.color",
                text_color_of(&r.popover.text),
                "showcase",
            )),
        "card.container" => info
            .colors(stated_claim(
                "fill",
                "card.container(NONE).fill",
                fill_of(
                    &r.card.container(WidgetState::NONE),
                    "card.container(NONE).fill",
                ),
                "showcase",
            ))
            .colors(edge_claim(
                "line",
                "card.container(NONE).stroke.color",
                stroke_color_of(&r.card.container(WidgetState::NONE)),
                stroke_width_of(&r.card.container(WidgetState::NONE)),
                "showcase",
            )),
        _ => info
            .colors(stated_claim(
                "fill",
                "tooltip.panel.fill",
                fill_of(&r.tooltip.panel, "tooltip.panel.fill"),
                "showcase",
            ))
            .colors(edge_claim(
                "line",
                "tooltip.panel.stroke.color",
                stroke_color_of(&r.tooltip.panel),
                stroke_width_of(&r.tooltip.panel),
                "showcase",
            ))
            .colors(stated_claim(
                "text",
                "tooltip.text.color",
                text_color_of(&r.tooltip.text),
                "showcase",
            )),
    }
}

/// Where the fill ends under a line aligned `align`, which lies inside the
/// part's edge at every alignment.
fn align_name(align: StrokeAlign) -> &'static str {
    match align {
        StrokeAlign::Center => "inside the edge, the fill to its centre line",
        StrokeAlign::Outside => "inside the edge, the fill to its inner edge",
        _ => "inside the edge, the fill under all of it",
    }
}

/// The layers as the model lists them, the front one first.
fn layers_text(layers: &[ShadowLayer]) -> String {
    if layers.is_empty() {
        return "stated as none".to_string();
    }
    layers
        .iter()
        .map(|l| {
            let c = l.color;
            format!(
                "{}({}, {}) blur {} spread {} #{:02x}{:02x}{:02x}{:02x}",
                if l.inset { "inset " } else { "" },
                l.offset_x,
                l.offset_y,
                l.blur,
                l.spread,
                channel(c.r),
                channel(c.g),
                channel(c.b),
                channel(c.a)
            )
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// A channel in `0.0..=1.0` as a byte.
fn channel(v: f32) -> u8 {
    (v.clamp(0.0, 1.0) * 255.0).round() as u8
}

/// A mark of the section: its id, its name, the mark where the theme shapes
/// it and states its size, stroke and colour, and its info.
type MarkSample = (&'static str, &'static str, Option<Mark>, WidgetInfo);

/// A mark the section shows: its id, its name, its shape, the icon style
/// that sizes and colours it, that style's home, and the way it points.
type MarkRow<'a> = (
    &'static str,
    &'static str,
    &'a Option<MarkShape>,
    &'a IconStyle,
    &'static str,
    gpui_base::Placement,
);

/// The check mark, the half-checked mark and the arrow to each side, each
/// where the theme shapes it.
fn marks(r: &ResolvedTheme) -> Vec<MarkSample> {
    use gpui_base::Placement;
    let check = r.checkbox.checkmark(WidgetState::CHECKED);
    let mixed = r.checkbox.checkmark(WidgetState::INDETERMINATE);
    let chevron = r.combo_box.chevron(WidgetState::NONE);
    let rows: [MarkRow<'_>; 6] = [
        (
            "overlays-mark-check",
            "marks.check",
            &r.marks.check,
            &check,
            "checkbox.checkmark(CHECKED)",
            Placement::Bottom,
        ),
        (
            "overlays-mark-mixed",
            "marks.mixed",
            &r.marks.mixed,
            &mixed,
            "checkbox.checkmark(INDETERMINATE)",
            Placement::Bottom,
        ),
        (
            "overlays-mark-arrow-down",
            "marks.arrow",
            &r.marks.arrow,
            &chevron,
            "combo_box.chevron(NONE)",
            Placement::Bottom,
        ),
        (
            "overlays-mark-arrow-up",
            "marks.arrow, up",
            &r.marks.arrow,
            &chevron,
            "combo_box.chevron(NONE)",
            Placement::Top,
        ),
        (
            "overlays-mark-arrow-left",
            "marks.arrow, left",
            &r.marks.arrow,
            &chevron,
            "combo_box.chevron(NONE)",
            Placement::Left,
        ),
        (
            "overlays-mark-arrow-right",
            "marks.arrow, right",
            &r.marks.arrow,
            &chevron,
            "combo_box.chevron(NONE)",
            Placement::Right,
        ),
    ];
    rows.into_iter()
        .filter_map(|(id, name, shape, style, home, to)| {
            let info = WidgetInfo::new("Mark").variant(name);
            let shape = shape.as_ref()?;
            let stated_all = style
                .stated
                .contains(IconStated::SIZE | IconStated::COLOR | IconStated::STROKE_WIDTH);
            let mark = style
                .stroke_width
                .filter(|_| stated_all)
                .map(|stroke| {
                    Mark::new(shape, px(style.size), px(stroke), native_theme_gpui::to_hsla(style.color))
                        .pointing(to)
                });
            let info = match (&mark, style.stroke_width) {
                (Some(_), Some(stroke)) => mark_claim(info, r, home)
                    .config("size", format!("{home}: {} px, its lines {stroke} px wide", style.size))
                    .instance("drawn by", "widgets::Mark: lines through the points scaled to the size, or boxes as quads, turned from the stated down arrow"),
                _ => info.instance("drawn by", format!("nothing: {home} states no size, colour or stroke width")),
            };
            Some((id, name, mark, info))
        })
        .collect()
}

/// `info` with the colour of the icon style at `home` a mark is drawn in.
fn mark_claim(info: WidgetInfo, r: &ResolvedTheme, home: &str) -> WidgetInfo {
    match home {
        "checkbox.checkmark(CHECKED)" => info.colors(stated_claim(
            "mark",
            "checkbox.checkmark(CHECKED).color",
            icon_color_of(&r.checkbox.checkmark(WidgetState::CHECKED)),
            "showcase",
        )),
        "checkbox.checkmark(INDETERMINATE)" => info.colors(stated_claim(
            "mark",
            "checkbox.checkmark(INDETERMINATE).color",
            icon_color_of(&r.checkbox.checkmark(WidgetState::INDETERMINATE)),
            "showcase",
        )),
        _ => info.colors(stated_claim(
            "mark",
            "combo_box.chevron(NONE).color",
            icon_color_of(&r.combo_box.chevron(WidgetState::NONE)),
            "showcase",
        )),
    }
}
