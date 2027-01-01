//! What the Charts page's widgets report about themselves (showcase-app spec §3.4).
//!
//! Every chart paints the same colours in light and in dark: no chart's
//! paint branches on the mode, so each claim below reads its token in both.

use gpui_component::{Colorize as _, theme::Theme};

use super::{WidgetInfo, claim, percent_text, px_text};
use crate::demo::{
    AREA_FILL_OPACITY, BAR_SERIES, PIE_INNER_RADIUS, PIE_OUTER_RADIUS, PIE_PAD_ANGLE, PIE_SLICES,
    RADAR_DIMENSIONS, RADAR_FILL_OPACITY, RADAR_MAX_VALUE, RADAR_SERIES, SAMPLE_MONTHS,
    SAMPLE_MONTHS_AREA, SAMPLE_OHLC, SANKEY_LINKS, SANKEY_NODES,
};
use crate::demo_charts::{
    PRICE_LINES, RADIAL_BARS, RADIAL_MAX_VALUE, SCATTER_POINTS, SCATTER_SERIES, priced_days,
};

/// `months` as the text of a "data" note: each month with its value.
fn months(months: &[(&str, f64)]) -> String {
    let points: Vec<String> = months
        .iter()
        .map(|(month, value)| format!("{month} {value}"))
        .collect();
    format!("{}, one point each", points.join(", "))
}

/// What every chart with axes draws the same way: the plot's own literals.
fn plot_axes(info: WidgetInfo) -> WidgetInfo {
    info.not_themeable(
        "axis text",
        "10px, a literal: the platform's font size does not reach a chart's labels (plot/label.rs, TEXT_SIZE)",
    )
    .not_themeable(
        "line widths",
        "1px, literals: the axis is a 1px stroke (plot/axis.rs, draw_axis) and each grid line a 1px quad (plot/grid.rs, line_bounds)",
    )
}

/// What the connector gives a chart's series colours, which the model does
/// not state.
fn series_colours(info: WidgetInfo) -> WidgetInfo {
    info.not_themeable(
        "series colours",
        "the model states no chart colours: chart_1 to chart_5 are gpui-component's own, its base blue lightened and darkened by 0.2 and 0.4, what Theme::apply_config gives a theme that leaves them out (gpui-component/theme/schema.rs, ThemeColor::apply_config; native-theme-gpui/colors.rs, assign_charts). Our gap",
    )
}

/// The guide a chart draws at the hovered point.
enum Guide {
    /// A dashed hairline, the Line and Area charts'.
    Dashed,
    /// A band as wide as the hovered bar or candle, the Bar and Candlestick
    /// charts' (`CrossLine::band`).
    Band,
    /// None: the Pie chart lifts the hovered slice instead.
    None,
}

/// What a chart paints under the pointer: gpui-component 0.9.1's charts are
/// interactive by default (chart/bar_chart.rs, BarChart::interactive), so the
/// hovered point gets a tooltip on the popover surface and the `guide`.
fn hover(info: WidgetInfo, t: &Theme, guide: Guide) -> WidgetInfo {
    let info = info
        .color(claim(
            "tooltip bg",
            "popover",
            t.popover,
            "gpui-component/styled.rs:199",
        ))
        .color(claim(
            "tooltip label",
            "muted_foreground",
            t.muted_foreground,
            "gpui-component/plot/tooltip.rs:546",
        ))
        .not_themeable("draw-in", "on first paint the data draws in over 1000ms on easeOutQuart (theme/mod.rs, PLOT_APPEAR and plot_appear_easing), and the tooltip waits for it; skipped under reduced motion, which this connector forwards from the platform (gpui-base/plot/appear.rs and motion/presence.rs); the page replays it on every visit");
    match guide {
        Guide::Dashed => info.color(claim(
            "guide line, dashed: border moved 20 % toward foreground in hue (the shorter way round the circle), saturation, lightness and alpha",
            "border",
            t.border.mix(t.foreground, 0.2),
            "gpui-component/plot/tooltip.rs:127",
        )),
        Guide::Band => info.color(claim(
            "guide band, foreground at 8%",
            "foreground",
            t.foreground.opacity(0.08),
            "gpui-component/plot/tooltip.rs:129",
        )),
        Guide::None => info,
    }
}

/// The Charts page's BarChart, its bars in `chart_1`.
pub fn bar_chart(t: &Theme) -> WidgetInfo {
    let info = WidgetInfo::new("BarChart")
        .color(claim("bars", "chart_1", t.chart_1, "showcase"))
        .color(claim(
            "axis labels",
            "muted_foreground",
            t.muted_foreground,
            "gpui-component/chart/bar_chart.rs:880",
        ))
        .color(claim(
            "axis line",
            "border",
            t.border,
            "gpui-component/chart/bar_chart.rs:850",
        ))
        .color(claim(
            "grid",
            "chart_grid",
            t.chart_grid,
            "gpui-component/chart/bar_chart.rs:916",
        ))
        .not_themeable(
            "colour source",
            "this demo picks the bars' colour, chart_1, through BarChart::fill; without it every bar is chart_2 (chart/bar_chart.rs, BarChart::paint), so chart_1 reaches a pixel only because an application asks for it. Upstream paints the colour at full strength while nothing is hovered",
        );
    let info = series_colours(plot_axes(info))
        .not_themeable(
            "grid",
            "dashed, 4px on and 2px off: a literal (chart/bar_chart.rs, BarChart::paint)",
        )
        .not_themeable(
            "bar corners",
            "square: Corners::all(px(0.)) unless BarChart::corner_radii sets others, so the theme radius does not reach them (chart/bar_chart.rs, BarChart::new)",
        )
        .instance("data", months(&SAMPLE_MONTHS))
        .instance(
            "series name",
            format!("{BAR_SERIES}, through BarChart::name: the label of the tooltip's row, which has none without it (chart/bar_chart.rs, BarChart::name)"),
        )
        .instance(
            "bar width",
            "the band's, the bands padded 0.4 between and 0.2 at the ends, so the bars widen with the chart (chart/bar_chart.rs, BarChart::band_scale)",
        )
        .instance(
            "labels",
            "every month under its bar: tick_margin is 1, the default, and BarChart::tick_margin would label every n-th (chart/bar_chart.rs, BarChart::tick_margin)",
        );
    hover(info, t, Guide::Band).not_themeable(
        "hover emphasis",
        "the bars away from the hovered one fade, the farther the more, by up to HOVER_DIM, 0.45, of their opacity -- a literal (chart/bar_chart.rs, HOVER_DIM)",
    )
}

/// The Charts page's LineChart, its line and dots in `chart_2`.
pub fn line_chart(t: &Theme) -> WidgetInfo {
    let info = WidgetInfo::new("LineChart")
        .color(claim("line", "chart_2", t.chart_2, "showcase"))
        .color(claim("dots", "chart_2", t.chart_2, "showcase"))
        .color(claim(
            "axis labels",
            "muted_foreground",
            t.muted_foreground,
            "gpui-component/chart/line_chart.rs:447",
        ))
        .color(claim(
            "axis line",
            "border",
            t.border,
            "gpui-component/chart/line_chart.rs:434",
        ))
        .color(claim(
            "grid",
            "chart_grid",
            t.chart_grid,
            "gpui-component/chart/mod.rs:504",
        ))
        .not_themeable(
            "colour source",
            "this demo picks chart_2 through LineChart::stroke, the colour the chart takes without one (chart/line_chart.rs, LineChart::paint); the dots take the line's colour, filled and edged",
        );
    let info = series_colours(plot_axes(info))
        .not_themeable(
            "grid",
            "dashed, 4px on and 2px off: a literal (chart/line_chart.rs, LineChart::paint)",
        )
        .not_themeable(
            "line width",
            "2px, and each dot 8px across: literals (chart/line_chart.rs, LineChart::paint)",
        )
        .instance("data", months(&SAMPLE_MONTHS))
        .instance(
            "curve",
            "natural, the default: a Catmull-Rom curve through the points (plot/shape/line.rs, build_path); LineChart::linear and step_after pick the others (chart/line_chart.rs, LineChart::natural)",
        )
        .instance(
            "dots",
            "on, through LineChart::dot: one on each point (chart/line_chart.rs, LineChart::dot)",
        );
    hover(info, t, Guide::Dashed)
}

/// The Charts page's AreaChart: one series, its line in `chart_3` over a
/// fill of `chart_3` at `AREA_FILL_OPACITY`.
pub fn area_chart(t: &Theme) -> WidgetInfo {
    let fill = percent_text(AREA_FILL_OPACITY);
    let info = WidgetInfo::new("AreaChart")
        .color(claim("line", "chart_3", t.chart_3, "showcase"))
        // The showcase asks for the series colour at AREA_FILL_OPACITY, and
        // upstream paints the fill as given (gpui-base/plot/shape/area.rs:192,
        // 204).
        .color(claim(
            "fill, faded",
            "chart_3",
            t.chart_3.opacity(AREA_FILL_OPACITY),
            "showcase",
        ))
        .color(claim(
            "axis labels",
            "muted_foreground",
            t.muted_foreground,
            "gpui-component/chart/area_chart.rs:451",
        ))
        .color(claim(
            "axis line",
            "border",
            t.border,
            "gpui-component/chart/area_chart.rs:438",
        ))
        .color(claim(
            "grid",
            "chart_grid",
            t.chart_grid,
            "gpui-component/chart/mod.rs:504",
        ))
        .not_themeable(
            "colour source",
            format!("this demo picks chart_3, and chart_3 at {fill} for the fill, through AreaChart::stroke and fill; without them a series is chart_2 over chart_2 at 40% (chart/area_chart.rs, AreaChart::paint), so chart_3 reaches a pixel only because an application asks for it"),
        );
    let info = series_colours(plot_axes(info))
        .not_themeable(
            "grid",
            "dashed, 4px on and 2px off: a literal (chart/area_chart.rs, AreaChart::paint)",
        )
        .not_themeable(
            "line width",
            "1px, a literal (plot/shape/area.rs, Area::path)",
        )
        .instance("data", months(&SAMPLE_MONTHS_AREA))
        .instance(
            "series",
            "one; each AreaChart::y adds another, and the n-th stroke and fill are the n-th series' (chart/area_chart.rs, AreaChart::y)",
        );
    hover(info, t, Guide::Dashed)
}

/// The Charts page's PieChart, a donut whose slices are `chart_1`,
/// `chart_2` and `chart_3` in `PIE_SLICES`' order.
pub fn pie_chart(t: &Theme) -> WidgetInfo {
    let slices: Vec<String> = PIE_SLICES
        .iter()
        .map(|(label, value)| format!("{label} {value}"))
        .collect();
    let info = WidgetInfo::new("PieChart")
        .variant("donut")
        .color(claim("first slice", "chart_1", t.chart_1, "showcase"))
        .color(claim("second slice", "chart_2", t.chart_2, "showcase"))
        .color(claim("third slice", "chart_3", t.chart_3, "showcase"))
        .not_themeable(
            "colour source",
            "this demo picks each slice's colour through PieChart::color; without it every slice is chart_2 (chart/pie_chart.rs, PieChart::slice_color), so chart_1 and chart_3 reach a pixel only because an application asks for them. Upstream paints each at full strength while nothing is hovered (chart/pie_chart.rs, PieChart::slice_emphasis)",
        );
    let info = series_colours(info)
        .instance(
            "slices",
            format!(
                "{}, in that order round the ring, each taking its share of the sum (plot/shape/pie.rs, Pie::arcs), and painted with the colour of its place above",
                slices.join(", ")
            ),
        )
        .instance(
            "inner radius",
            format!(
                "{}px, so a donut; 0 would fill the centre (chart/pie_chart.rs, PieChart::inner_radius)",
                px_text(PIE_INNER_RADIUS)
            ),
        )
        .instance(
            "outer radius",
            format!(
                "{}px; without one upstream takes 40% of the chart's height (chart/pie_chart.rs, PieChart::resolve_outer_radius)",
                px_text(PIE_OUTER_RADIUS)
            ),
        )
        .instance(
            "pad angle",
            format!(
                "{PIE_PAD_ANGLE} radians between slices (chart/pie_chart.rs, PieChart::pad_angle)"
            ),
        )
        .instance(
            "labels",
            "none: PieChart::label would draw one outside the ring for each slice (chart/pie_chart.rs, PieChart::label)",
        );
    hover(info, t, Guide::None).not_themeable(
        "hover emphasis",
        "the hovered slice lifts outward by HOVER_LIFT, 6px, and the others fade by HOVER_DIM, 0.35, of their opacity -- literals (chart/pie_chart.rs, HOVER_LIFT and HOVER_DIM)",
    )
}

/// The Charts page's CandlestickChart, each candle `chart_bullish` or
/// `chart_bearish` by its own open and close.
pub fn candlestick_chart(t: &Theme) -> WidgetInfo {
    // Upstream's rule: a candle is bullish only where it closes above its
    // open (chart/candlestick_chart.rs:422, inside the draw-in reveal,
    // :394-396).
    let days = |bullish: bool| -> String {
        let days: Vec<&str> = SAMPLE_OHLC
            .iter()
            .filter(|(_, open, _, _, close)| (close > open) == bullish)
            .map(|(day, ..)| *day)
            .collect();
        days.join(", ")
    };
    let info = WidgetInfo::new("CandlestickChart")
        .color(claim(
            "bullish candles",
            "chart_bullish",
            t.chart_bullish,
            "gpui-component/chart/candlestick_chart.rs:268",
        ))
        .color(claim(
            "bearish candles",
            "chart_bearish",
            t.chart_bearish,
            "gpui-component/chart/candlestick_chart.rs:269",
        ))
        .color(claim(
            "axis labels",
            "muted_foreground",
            t.muted_foreground,
            "gpui-component/chart/candlestick_chart.rs:370",
        ))
        .color(claim(
            "axis line",
            "border",
            t.border,
            "gpui-component/chart/candlestick_chart.rs:362",
        ))
        .color(claim(
            "grid",
            "border",
            t.border,
            "gpui-component/chart/candlestick_chart.rs:380",
        ))
        .not_themeable(
            "candle colours",
            "chart_bullish up and chart_bearish down, which the connector writes from its success and danger colours -- green and red only where the platform's are. CandlestickChart::bullish and ::bearish replace them (chart/candlestick_chart.rs, candle_colors)",
        );
    let info = plot_axes(info)
        .not_themeable(
            "grid",
            "dashed, 4px on and 2px off: a literal (chart/candlestick_chart.rs, CandlestickChart::paint)",
        )
        .not_themeable(
            "wick",
            "1px, a literal (chart/candlestick_chart.rs, CandlestickChart::paint)",
        )
        .instance(
            "candles",
            format!(
                "{} close above their open and are bullish; {} do not and are bearish. Upstream calls a candle bullish only where it closes above its open, so one that closes at its open is bearish too, and paints its wick and body in the one colour (chart/candlestick_chart.rs, CandlestickChart::paint)",
                days(true),
                days(false)
            ),
        )
        .instance(
            "body width",
            "0.8 of the band, the default (chart/candlestick_chart.rs, CandlestickChart::body_width_ratio)",
        );
    hover(info, t, Guide::Band)
}

/// The Charts page's RadarChart: two series, their lines in `chart_1` and
/// `chart_2` over fills of the same at `RADAR_FILL_OPACITY`.
pub fn radar_chart(t: &Theme) -> WidgetInfo {
    let fill = percent_text(RADAR_FILL_OPACITY);
    let [first, second] = RADAR_SERIES;
    let dimensions: Vec<String> = RADAR_DIMENSIONS
        .iter()
        .map(|(dimension, a, b)| format!("{dimension} {a} / {b}"))
        .collect();
    let info = WidgetInfo::new("RadarChart")
        .color(claim("first series", "chart_1", t.chart_1, "showcase"))
        .color(claim(
            "first series fill, faded",
            "chart_1",
            t.chart_1.opacity(RADAR_FILL_OPACITY),
            "showcase",
        ))
        .color(claim("second series", "chart_2", t.chart_2, "showcase"))
        .color(claim(
            "second series fill, faded",
            "chart_2",
            t.chart_2.opacity(RADAR_FILL_OPACITY),
            "showcase",
        ))
        .color(claim(
            "dimension labels",
            "muted_foreground",
            t.muted_foreground,
            "gpui-component/chart/radar_chart.rs:577",
        ))
        .color(claim(
            "grid rings and spokes",
            "chart_grid",
            t.chart_grid,
            "gpui-component/chart/radar_chart.rs:521",
        ))
        .color(claim(
            "hovered dots' 1px edge",
            "background",
            t.background,
            "gpui-component/chart/radar_chart.rs:674",
        ))
        // The halo is the dot's fill, the series colour, at 20%
        // (gpui-component/plot/tooltip.rs:265).
        .color(claim(
            "first series' hover halo, faded",
            "chart_1",
            t.chart_1.opacity(0.2),
            "showcase",
        ))
        .color(claim(
            "second series' hover halo, faded",
            "chart_2",
            t.chart_2.opacity(0.2),
            "showcase",
        ))
        .not_themeable(
            "colour source",
            format!("this demo picks chart_1 and chart_2, each with itself at {fill} for its fill, through RadarChart::stroke and fill; without them the n-th series is the n-th of chart_1 to chart_5 over itself at 30% (chart/radar_chart.rs, RadarChart::series_stroke_from and RadarChart::paint)"),
        );
    let info = series_colours(info)
        .not_themeable(
            "label text",
            "10px, a literal: the platform's font size does not reach a chart's labels (plot/label.rs, TEXT_SIZE)",
        )
        .not_themeable(
            "line widths",
            "each series 2px (chart/radar_chart.rs, RadarChart::paint), each grid ring 1px, the stroke width RadialLine's Default sets (gpui-base/plot/shape/radial_line.rs:40-52, Default) and each spoke 1px (gpui-base/plot/mod.rs, polygon): literals",
        )
        .instance(
            "data",
            format!(
                "{}, clockwise from 12 o'clock, one spoke each; {first} / {second}",
                dimensions.join(", ")
            ),
        )
        .instance(
            "series",
            format!("two, {first} and {second}; each RadarChart::value adds another (chart/radar_chart.rs, RadarChart::value)"),
        )
        .instance(
            "outer ring",
            format!(
                "{RADAR_MAX_VALUE}, through RadarChart::max_value; without it the largest value of any series (chart/radar_chart.rs, RadarChart::scale)"
            ),
        )
        .instance(
            "grid",
            "4 rings, the default (chart/radar_chart.rs, DEFAULT_GRID_LEVELS); the outer one 40% of the chart's height from the centre, the default (chart/radar_chart.rs, RadarChart::resolve_outer_radius)",
        )
        .instance(
            "dots",
            "off: RadarChart::dot would draw one on each vertex (chart/radar_chart.rs, RadarChart::dot)",
        );
    hover(info, t, Guide::None).not_themeable(
        "hover emphasis",
        "no guide: each series marks the hovered spoke with an 8px dot in its colour (chart/mod.rs, HOVER_DOT_SIZE), edged 1px in background, over a halo of its colour at 20% that grows out of the dot to 20px as the hover fades in (chart/mod.rs, HOVER_HALO_SIZE; plot/tooltip.rs, Dot)",
    )
}

/// The Charts page's SankeyChart, its nodes `chart_1` to `chart_5` in
/// `SANKEY_NODES`' order.
pub fn sankey_chart(t: &Theme) -> WidgetInfo {
    let links: Vec<String> = SANKEY_LINKS
        .iter()
        .filter_map(|&(source, target, value)| {
            let source = SANKEY_NODES.get(source)?;
            let target = SANKEY_NODES.get(target)?;
            Some(format!("{source} to {target} {value}"))
        })
        .collect();
    let info = WidgetInfo::new("SankeyChart")
        .color(claim("first node", "chart_1", t.chart_1, "showcase"))
        .color(claim("second node", "chart_2", t.chart_2, "showcase"))
        .color(claim("third node", "chart_3", t.chart_3, "showcase"))
        .color(claim("fourth node", "chart_4", t.chart_4, "showcase"))
        .color(claim("fifth node", "chart_5", t.chart_5, "showcase"))
        .color(claim(
            "node labels",
            "muted_foreground",
            t.muted_foreground,
            "gpui-component/chart/sankey_chart.rs:405",
        ))
        .not_themeable(
            "colour source",
            "this demo picks each node's colour through SankeyChart::node_color; without it the n-th node is the n-th of chart_1 to chart_5 (chart/sankey_chart.rs, SankeyChart::paint), so the same colours",
        )
        .not_themeable(
            "links",
            "each a gradient from its source node's colour to its target's, at 0.3 of their opacity, the default (chart/sankey_chart.rs, DEFAULT_LINK_OPACITY)",
        );
    let info = series_colours(info)
        .not_themeable(
            "label text",
            "10px, a literal: the platform's font size does not reach a chart's labels (plot/label.rs, TEXT_SIZE)",
        )
        .not_themeable(
            "node corners",
            "square: no radius unless SankeyChart::node_corner_radius sets one, so the theme radius does not reach them (chart/sankey_chart.rs, SankeyChart::node_corner_radius)",
        )
        .instance(
            "data",
            format!("{} nodes, {}; links {}", SANKEY_NODES.len(), SANKEY_NODES.join(", "), links.join(", ")),
        )
        .instance(
            "nodes",
            "10px wide and 16px apart in a column, the defaults (chart/sankey_chart.rs, DEFAULT_NODE_WIDTH and DEFAULT_NODE_PADDING), each as tall as its larger flow, in or out",
        )
        .instance(
            "labels",
            "each node's name through SankeyChart::node_label, beside the first and last columns and above the middle one; SankeyChart::value_label would add its flow above it (chart/sankey_chart.rs, SankeyChart::node_labels)",
        )
        .instance(
            "tooltip",
            "the hovered node's name as its title (node_label) and as the label of its row (SankeyChart::tooltip_name), beside the node's flow, the larger of what flows in and out; without tooltip_name the row has no label (chart/sankey_chart.rs, SankeyChart::tooltip)",
        );
    hover(info, t, Guide::None).not_themeable(
        "hover emphasis",
        "no guide: the links away from the hovered node fade by HOVER_DIM, 0.7, of their opacity -- a literal (chart/sankey_chart.rs, HOVER_DIM)",
    )
}

/// The Charts page's RadialBarChart, its bars in `chart_1`, `chart_2` and
/// `chart_3` from the innermost out, in `RADIAL_BARS`' order.
pub fn radial_bar_chart(t: &Theme) -> WidgetInfo {
    let bars: Vec<String> = RADIAL_BARS
        .iter()
        .map(|(label, value)| format!("{label} {value}"))
        .collect();
    // The track is the bar's own colour at TRACK_OPACITY
    // (gpui-component/chart/radial_bar_chart.rs:371).
    let info = WidgetInfo::new("RadialBarChart")
        .color(claim("first bar", "chart_1", t.chart_1, "showcase"))
        .color(claim("second bar", "chart_2", t.chart_2, "showcase"))
        .color(claim("third bar", "chart_3", t.chart_3, "showcase"))
        .color(claim(
            "first bar's track, faded",
            "chart_1",
            t.chart_1.opacity(0.2),
            "showcase",
        ))
        .color(claim(
            "second bar's track, faded",
            "chart_2",
            t.chart_2.opacity(0.2),
            "showcase",
        ))
        .color(claim(
            "third bar's track, faded",
            "chart_3",
            t.chart_3.opacity(0.2),
            "showcase",
        ))
        .not_themeable(
            "colour source",
            "this demo picks each bar's colour through RadialBarChart::color; without it every bar is chart_2 (chart/radial_bar_chart.rs, RadialBarChart::bar_color), so chart_1 and chart_3 reach a pixel only because an application asks for them. Each bar's track is its own colour at 20%, a literal (chart/radial_bar_chart.rs, TRACK_OPACITY)",
        );
    let info = series_colours(info)
        .instance(
            "bars",
            format!(
                "{}, from the innermost out, and painted with the colours in that order",
                bars.join(", ")
            ),
        )
        .instance(
            "full circle",
            format!(
                "{RADIAL_MAX_VALUE}, through RadialBarChart::max_value; without it the largest value (chart/radial_bar_chart.rs, RadialBarChart::resolve_max_value). A bar starts at 12 o'clock and runs clockwise"
            ),
        )
        .instance(
            "radii",
            "the defaults: the outer 40% of the chart's height and the inner 30% of the outer (chart/radial_bar_chart.rs, RadialBarChart::radii), the bars a fifth of their pitch apart (chart/radial_bar_chart.rs, BAR_GAP)",
        )
        .instance(
            "labels",
            "none: a RadialBarChart draws no text, and names a bar in its tooltip alone, through RadialBarChart::tooltip_name (chart/radial_bar_chart.rs, RadialBarChart::tooltip_name)",
        );
    hover(info, t, Guide::None).not_themeable(
        "hover emphasis",
        "no guide: the bars away from the hovered one fade by HOVER_DIM, 0.45, of their opacity and the tracks stay -- a literal (chart/radial_bar_chart.rs, HOVER_DIM)",
    )
}

/// The Charts page's ScatterChart: two series in the colours the chart
/// takes from the theme itself, `chart_2` and `chart_4`.
pub fn scatter_chart(t: &Theme) -> WidgetInfo {
    let [first, second] = SCATTER_SERIES;
    let points: Vec<String> = SCATTER_POINTS
        .iter()
        .map(|(x, a, b)| format!("{x}: {a} / {b}"))
        .collect();
    let info = WidgetInfo::new("ScatterChart")
        .color(claim(
            "first series' dots",
            "chart_2",
            t.chart_2,
            "gpui-component/chart/scatter_chart.rs:324",
        ))
        .color(claim(
            "second series' dots",
            "chart_4",
            t.chart_4,
            "gpui-component/chart/scatter_chart.rs:325",
        ))
        .color(claim(
            "x axis labels",
            "muted_foreground",
            t.muted_foreground,
            "gpui-component/chart/scatter_chart.rs:401",
        ))
        .color(claim(
            "y axis labels",
            "muted_foreground",
            t.muted_foreground,
            "gpui-component/chart/mod.rs:601",
        ))
        .color(claim(
            "axis line",
            "border",
            t.border,
            "gpui-component/chart/scatter_chart.rs:396",
        ))
        .color(claim(
            "grid",
            "chart_grid",
            t.chart_grid,
            "gpui-component/chart/mod.rs:554",
        ))
        .color(claim(
            "hovered dots' 1px edge",
            "background",
            t.background,
            "gpui-component/chart/scatter_chart.rs:509",
        ))
        // The halo is the dot's fill, the series colour, at 20%
        // (gpui-component/plot/tooltip.rs:265).
        .color(claim(
            "first series' hover halo, faded",
            "chart_2",
            t.chart_2.opacity(0.2),
            "gpui-component/chart/scatter_chart.rs:324",
        ))
        .color(claim(
            "second series' hover halo, faded",
            "chart_4",
            t.chart_4.opacity(0.2),
            "gpui-component/chart/scatter_chart.rs:325",
        ))
        .not_themeable(
            "colour source",
            "the chart's own choice, which this demo leaves: the n-th series is the n-th of chart_2, chart_4, chart_1, chart_5 and chart_3 (chart/scatter_chart.rs, ScatterChart::series_fill); ScatterChart::fill replaces it",
        );
    let info = series_colours(plot_axes(info))
        .not_themeable(
            "grid",
            "both ways, a line at each tick, dashed, 4px on and 2px off: a literal (chart/mod.rs, PointAxes::paint_grid)",
        )
        .not_themeable(
            "dot size",
            "8px across, a literal (chart/mod.rs, HOVER_DOT_SIZE)",
        )
        .instance(
            "data",
            format!("{}, as x: {first} / {second}", points.join(", ")),
        )
        .instance(
            "series",
            format!("two, {first} and {second}; each ScatterChart::y adds another (chart/scatter_chart.rs, ScatterChart::y)"),
        )
        .instance(
            "axes",
            "each from zero to a round number past its largest value (chart/scatter_chart.rs, axis_domain), at 5 ticks (chart/scatter_chart.rs, TICK_COUNT); the y axis's labels on, through ScatterChart::y_axis (chart/scatter_chart.rs, ScatterChart::y_axis)",
        );
    hover(info, t, Guide::Dashed).not_themeable(
        "hover emphasis",
        "a point takes the hover within 10px, half the halo's width (chart/scatter_chart.rs, ScatterChart::tooltip_state); the guide runs both ways through it, and each series marks the hovered x with a dot 2px larger than the one at rest, edged 1px in background, over a halo of its colour at 20% (chart/mod.rs, HOVER_HALO_SIZE; plot/tooltip.rs, Dot)",
    )
}

/// The Charts page's CandlestickChart with the `PRICE_LINES` over its
/// candles, in `chart_1` and `chart_2`, and its y axis labelled.
pub fn candlestick_chart_with_lines(t: &Theme) -> WidgetInfo {
    let [average, midpoint] = PRICE_LINES;
    let lines: Vec<String> = priced_days()
        .iter()
        .map(|day| {
            let average = day
                .average
                .map_or_else(|| "none".to_string(), |average| format!("{average:.1}"));
            format!("{} {average} / {:.1}", day.day, day.midpoint())
        })
        .collect();
    candlestick_chart(t)
        .variant("price lines and y axis")
        .color(claim("first price line", "chart_1", t.chart_1, "showcase"))
        .color(claim("second price line", "chart_2", t.chart_2, "showcase"))
        .color(claim(
            "y axis labels",
            "muted_foreground",
            t.muted_foreground,
            "gpui-component/chart/mod.rs:601",
        ))
        .not_themeable(
            "price line width",
            "2px, a literal (chart/candlestick_chart.rs, CandlestickChart::paint)",
        )
        .not_themeable(
            "price line colours",
            "the application's: CandlestickChart::line takes one with each line and has no default; this demo passes chart_1 and chart_2, which the model does not state (chart/candlestick_chart.rs, CandlestickChart::line)",
        )
        .instance(
            "price lines",
            format!(
                "{average} / {midpoint}: {}. A line leaves a gap where it has no price, and its prices extend the scale and stand in the tooltip (chart/candlestick_chart.rs, CandlestickChart::line)",
                lines.join(", ")
            ),
        )
        .instance(
            "y axis",
            "on, through CandlestickChart::y_axis, its 5 labels in a gutter left of the plot, the defaults of y_tick_count and y_axis_label_placement (chart/candlestick_chart.rs, CandlestickChart::y_axis_label_placement)",
        )
}
