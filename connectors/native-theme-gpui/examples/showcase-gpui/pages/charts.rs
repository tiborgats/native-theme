//! The Charts page.

use gpui::{Context, IntoElement, ParentElement, Styled, prelude::*};

use crate::app::Showcase;
use crate::demo;
use crate::demo_charts;
use crate::pages::page_root;
use crate::{
    CHARTS_AREA_CHART, CHARTS_BAR_CHART, CHARTS_CANDLESTICK_CHART, CHARTS_CANDLESTICK_LINES,
    CHARTS_LINE_CHART, CHARTS_PIE_CHART, CHARTS_RADAR_CHART, CHARTS_RADIAL_BAR_CHART,
    CHARTS_SANKEY_CHART, CHARTS_SCATTER_CHART,
};

impl Showcase {
    // -----------------------------------------------------------------------
    // Page: Charts
    // -----------------------------------------------------------------------
    pub(crate) fn render_charts_page(
        &self,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + InteractiveElement {
        let ui = &self.info_ui;
        page_root(cx)
            .flex_1()
            .child(demo::heading(
                ui,
                cx,
                "charts-heading-bar-chart",
                "BarChart",
            ))
            .child(demo::bar_chart(ui, cx, CHARTS_BAR_CHART))
            .child(demo::heading(
                ui,
                cx,
                "charts-heading-line-chart",
                "LineChart",
            ))
            .child(demo::line_chart(ui, cx, CHARTS_LINE_CHART))
            .child(demo::heading(
                ui,
                cx,
                "charts-heading-area-chart",
                "AreaChart",
            ))
            .child(demo::area_chart(ui, cx, CHARTS_AREA_CHART))
            .child(demo::heading(
                ui,
                cx,
                "charts-heading-pie-chart",
                "PieChart (donut)",
            ))
            .child(demo::pie_chart(ui, cx, CHARTS_PIE_CHART))
            .child(demo::heading(
                ui,
                cx,
                "charts-heading-candlestick-chart",
                "CandlestickChart",
            ))
            .child(demo::candlestick_chart(ui, cx, CHARTS_CANDLESTICK_CHART))
            .child(demo::heading(
                ui,
                cx,
                "charts-heading-candlestick-lines",
                "CandlestickChart (price lines and y axis)",
            ))
            .child(demo_charts::candlestick_chart_with_lines(
                ui,
                cx,
                CHARTS_CANDLESTICK_LINES,
            ))
            .child(demo::heading(
                ui,
                cx,
                "charts-heading-radar-chart",
                "RadarChart",
            ))
            .child(demo::radar_chart(ui, cx, CHARTS_RADAR_CHART))
            .child(demo::heading(
                ui,
                cx,
                "charts-heading-radial-bar-chart",
                "RadialBarChart",
            ))
            .child(demo_charts::radial_bar_chart(
                ui,
                cx,
                CHARTS_RADIAL_BAR_CHART,
            ))
            .child(demo::heading(
                ui,
                cx,
                "charts-heading-scatter-chart",
                "ScatterChart",
            ))
            .child(demo_charts::scatter_chart(ui, cx, CHARTS_SCATTER_CHART))
            .child(demo::heading(
                ui,
                cx,
                "charts-heading-sankey-chart",
                "SankeyChart",
            ))
            .child(demo::sankey_chart(ui, cx, CHARTS_SANKEY_CHART))
    }
}
