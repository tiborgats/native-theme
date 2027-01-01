//! The Charts page's charts that stand in a file of their own beside
//! `demo.rs`: the `RadialBarChart`, the `ScatterChart`, and the
//! `CandlestickChart` with price lines and a y axis, each with its sample.

use gpui::{App, Div, Entity, Hsla, Stateful, prelude::*};
use gpui_component::{
    ActiveTheme,
    chart::{CandlestickChart, RadialBarChart, ScatterChart},
};

use crate::demo::{CHART_HEIGHT, SAMPLE_OHLC};
use crate::info::{self, InfoExt, InfoRegistry};

/// The RadialBarChart's bars, as `(label, value)`, from the innermost out,
/// which take `chart_1`, `chart_2` and `chart_3`.
pub(crate) const RADIAL_BARS: [(&str, f64); 3] =
    [("Processor", 62.), ("Memory", 48.), ("Storage", 81.)];

/// The value a RadialBarChart's bar goes all the way round at: the
/// showcase's own, as the model states no chart.
pub(crate) const RADIAL_MAX_VALUE: f64 = 100.;

/// The ScatterChart's points, as `(x, first series, second series)`.
pub(crate) const SCATTER_POINTS: [(f64, f64, f64); 7] = [
    (1., 12., 30.),
    (2.5, 18., 26.),
    (3., 15., 34.),
    (4.5, 24., 21.),
    (6., 27., 17.),
    (7.5, 35., 19.),
    (9., 31., 8.),
];

/// The names of the ScatterChart's two series, in the order they are added.
pub(crate) const SCATTER_SERIES: [&str; 2] = ["First run", "Second run"];

/// The names of the two price lines over the CandlestickChart, in the order
/// they are added: the mean of the last [`AVERAGE_DAYS`] closes, and the
/// middle of each day's high and low.
pub(crate) const PRICE_LINES: [&str; 2] = ["3-day average", "Midpoint"];

/// How many closes the first of [`PRICE_LINES`] is the mean of.
const AVERAGE_DAYS: usize = 3;

/// A day of `SAMPLE_OHLC` with what the price lines read from it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PricedDay {
    /// The day's name.
    pub(crate) day: &'static str,
    /// The day's opening price.
    pub(crate) open: f64,
    /// The day's highest price.
    pub(crate) high: f64,
    /// The day's lowest price.
    pub(crate) low: f64,
    /// The day's closing price.
    pub(crate) close: f64,
    /// The mean of this close and the ones before it, [`AVERAGE_DAYS`] in
    /// all; `None` where fewer days lie behind it.
    pub(crate) average: Option<f64>,
}

impl PricedDay {
    /// The middle of the day's high and low.
    pub(crate) fn midpoint(&self) -> f64 {
        f64::midpoint(self.high, self.low)
    }
}

/// `SAMPLE_OHLC` with each day's average.
pub(crate) fn priced_days() -> Vec<PricedDay> {
    SAMPLE_OHLC
        .iter()
        .enumerate()
        .map(|(ix, &(day, open, high, low, close))| PricedDay {
            day,
            open,
            high,
            low,
            close,
            average: SAMPLE_OHLC
                .get(..=ix)
                .and_then(|days| days.last_chunk::<AVERAGE_DAYS>())
                .map(|days| days.iter().map(|day| day.4).sum::<f64>() / days.len() as f64),
        })
        .collect()
}

/// A `RadialBarChart` of `RADIAL_BARS`, its bars in `chart_1`, `chart_2` and
/// `chart_3`, each over the track upstream draws in the bar's own colour.
pub(crate) fn radial_bar_chart(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
) -> Stateful<Div> {
    type Bar = (&'static str, f64, Hsla);
    let t = cx.theme();
    let bars: Vec<Bar> = RADIAL_BARS
        .iter()
        .zip([t.chart_1, t.chart_2, t.chart_3])
        .map(|(&(label, value), color)| (label, value, color))
        .collect();
    RadialBarChart::new(bars)
        .value(|d: &Bar| d.1)
        .max_value(RADIAL_MAX_VALUE)
        .color(|d: &Bar| d.2)
        .tooltip_name(|d: &Bar| d.0.into())
        .info(ui, id, info::charts::radial_bar_chart(t))
        .h(CHART_HEIGHT)
        .w_full()
        .debug_selector(move || id.into())
}

/// A `ScatterChart` of `SCATTER_POINTS`: two series in the colours the chart
/// takes from the theme by itself.
pub(crate) fn scatter_chart(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
) -> Stateful<Div> {
    type Sample = (f64, f64, f64);
    let [first, second] = SCATTER_SERIES;
    ScatterChart::new(SCATTER_POINTS)
        .x(|d: &Sample| d.0)
        .y(|d: &Sample| d.1)
        .name(first)
        .y(|d: &Sample| d.2)
        .name(second)
        .y_axis(true)
        .info(ui, id, info::charts::scatter_chart(cx.theme()))
        .h(CHART_HEIGHT)
        .w_full()
        .debug_selector(move || id.into())
}

/// A `CandlestickChart` of [`priced_days`] with the two `PRICE_LINES` over
/// its candles, in `chart_1` and `chart_2`, and the y axis's labels shown.
pub(crate) fn candlestick_chart_with_lines(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
) -> Stateful<Div> {
    let t = cx.theme();
    let [average, midpoint] = PRICE_LINES;
    CandlestickChart::new(priced_days())
        .x(|d: &PricedDay| d.day)
        .open(|d: &PricedDay| d.open)
        .high(|d: &PricedDay| d.high)
        .low(|d: &PricedDay| d.low)
        .close(|d: &PricedDay| d.close)
        .line(average, t.chart_1, |d: &PricedDay| d.average)
        .line(midpoint, t.chart_2, |d: &PricedDay| Some(d.midpoint()))
        .y_axis(true)
        .y_tick_format(|value| format!("{value:.0}"))
        .tooltip_value(|_: &PricedDay, _, value| format!("{value:.1}").into())
        .info(ui, id, info::charts::candlestick_chart_with_lines(t))
        .h(CHART_HEIGHT)
        .w_full()
        .debug_selector(move || id.into())
}
