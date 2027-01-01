//! The Inputs page's samples of gpui-component's own controls the page's
//! other parts have no place for: a `Select` and a `Combobox` whose rows are
//! each as tall as their text, and a `DatePicker` of another time zone.

use gpui::{
    App, Context, Div, Entity, IntoElement, Pixels, SharedString, Stateful, StyleRefinement,
    Window, div, prelude::*, px,
};
#[cfg(feature = "widgets")]
use gpui_component::date_picker::{DatePicker, DatePickerState};
use gpui_component::{
    ActiveTheme, IndexPath,
    combobox::{Combobox, ComboboxState},
    searchable_list::SearchableListItem,
    select::{SearchableVec, Select, SelectState},
    v_flex,
};
use native_theme::WidgetState;

use crate::app::Showcase;
use crate::info::{self, InfoExt, InfoRegistry, native_info};
use crate::support::{refined, resolved};

/// The ids and debug selectors of the samples, which
/// `the_tall_rows_are_each_as_tall_as_their_text` opens.
pub(crate) const TALL_SELECT: &str = "inputs-tall-select";
pub(crate) const TALL_COMBOBOX: &str = "inputs-tall-combobox";
#[cfg(feature = "widgets")]
const ZONED_DATE_PICKER: &str = "inputs-zoned-date-picker";

/// The choices of [`tall_select`] and [`tall_combobox`], as `(title,
/// detail, debug selector)`: one of one line, one of two, and one whose
/// detail is wider than the menu.
const TALL_CHOICES: [(&str, Option<&str>, &str); 3] = [
    ("Power save", None, "tall-choice-0"),
    ("Balanced", Some("Standard performance"), "tall-choice-1"),
    (
        "Performance",
        Some(
            "The processor runs as fast as it can; the fans may be heard, and the battery \
             lasts for a shorter time",
        ),
        "tall-choice-2",
    ),
];

/// The width of [`tall_select`] and [`tall_combobox`], and so of their
/// menus: the showcase's own, narrower than [`TALL_CHOICES`]' longest detail.
const TALL_WIDTH: Pixels = px(260.);

/// The hours the time zone of [`zoned_date_picker`] is ahead of UTC: the
/// farthest any is, so its today is most often not the system's.
#[cfg(feature = "widgets")]
const ZONE_HOURS: i8 = 14;

/// A choice whose row is its title and, under it, its detail.
#[derive(Clone)]
pub(crate) struct TallChoice {
    title: SharedString,
    detail: Option<SharedString>,
    selector: &'static str,
}

impl SearchableListItem for TallChoice {
    type Value = SharedString;

    fn title(&self) -> SharedString {
        self.title.clone()
    }

    fn value(&self) -> &SharedString {
        &self.title
    }

    fn render(&self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let selector = self.selector;
        v_flex()
            .debug_selector(move || selector.into())
            .child(self.title.clone())
            .children(
                self.detail
                    .clone()
                    .map(|detail| div().text_xs().child(detail)),
            )
    }
}

/// [`TALL_CHOICES`] as the delegate of a `Select` or a `Combobox`.
fn tall_choices() -> SearchableVec<TallChoice> {
    SearchableVec::new(
        TALL_CHOICES
            .iter()
            .map(|&(title, detail, selector)| TallChoice {
                title: title.into(),
                detail: detail.map(SharedString::from),
                selector,
            })
            .collect::<Vec<_>>(),
    )
}

/// The states of the samples of this module.
pub(crate) struct InputsKit {
    select: Entity<SelectState<SearchableVec<TallChoice>>>,
    combobox: Entity<ComboboxState<SearchableVec<TallChoice>>>,
    #[cfg(feature = "widgets")]
    zoned_date: Entity<DatePickerState>,
}

impl InputsKit {
    pub(crate) fn new(window: &mut Window, cx: &mut Context<Showcase>) -> Self {
        Self {
            select: cx
                .new(|cx| SelectState::new(tall_choices(), Some(IndexPath::new(1)), window, cx)),
            combobox: cx.new(|cx| {
                ComboboxState::new(tall_choices(), vec![IndexPath::new(1)], window, cx)
                    .multiple(true)
            }),
            #[cfg(feature = "widgets")]
            zoned_date: cx.new(|cx| {
                DatePickerState::new(window, cx)
                    .time_zone(jiff::tz::TimeZone::fixed(jiff::tz::offset(ZONE_HOURS)))
            }),
        }
    }
}

/// `combo_box.field(NONE)`'s fill and line as the installed 0.8.0 theme
/// states them, for a trigger of gpui-component's own, which paints upstream's
/// first and refines itself with the caller's style after (select.rs,
/// `SelectState::render`; combobox.rs, `render_trigger_container`); `None`
/// where the theme states no fill gpui can take.
fn trigger_colours(cx: &App) -> Option<StyleRefinement> {
    let rest = resolved(cx)?.combo_box.field(WidgetState::NONE);
    let fill = native_theme_gpui::fill_of(&rest, "combo_box.field(NONE).fill")
        .ok()
        .flatten()?;
    let style = StyleRefinement::default().bg(fill);
    Some(match native_theme_gpui::stroke_color_of(&rest) {
        Some(edge) => style.border_color(edge),
        None => style,
    })
}

/// gpui-component's own `Select` over [`TALL_CHOICES`] with
/// `variable_item_height(true)`, refined by `geometry::select` and
/// [`trigger_colours`]: each row as tall as its text, which wraps at the
/// menu's width. The connector's `widgets::DropDown`, the page's other
/// drop-downs under a native theme, gives its rows one height.
pub(crate) fn tall_select(ui: &Entity<InfoRegistry>, cx: &App, kit: &InputsKit) -> Stateful<Div> {
    let mut select_info = info::inputs_kit::tall_select(cx.theme(), resolved(cx));
    let select = native_info(
        Select::new(&kit.select).variable_item_height(true),
        cx,
        native_theme_gpui::geometry::select,
        "select",
        &mut select_info,
    );
    div()
        .w(TALL_WIDTH)
        .child(refined(select, trigger_colours(cx).as_ref()))
        .info(ui, TALL_SELECT, select_info)
        .debug_selector(|| TALL_SELECT.into())
}

/// gpui-component's own `Combobox` of several choices over [`TALL_CHOICES`]
/// with `variable_item_height(true)`, refined by `geometry::combobox` and
/// [`trigger_colours`], as [`tall_select`] is.
pub(crate) fn tall_combobox(ui: &Entity<InfoRegistry>, cx: &App, kit: &InputsKit) -> Stateful<Div> {
    let mut combobox_info = info::inputs_kit::tall_combobox(cx.theme(), resolved(cx));
    let combobox = native_info(
        Combobox::new(&kit.combobox)
            .variable_item_height(true)
            .search_placeholder("Filter…"),
        cx,
        native_theme_gpui::geometry::combobox,
        "combobox",
        &mut combobox_info,
    );
    div()
        .w(TALL_WIDTH)
        .child(refined(combobox, trigger_colours(cx).as_ref()))
        .info(ui, TALL_COMBOBOX, combobox_info)
        .debug_selector(|| TALL_COMBOBOX.into())
}

/// A `DatePicker` whose today is that of the time zone [`ZONE_HOURS`] ahead
/// of UTC. Only with the theme-drawn widgets, whose feature brings `jiff`,
/// the crate of the time zone's type.
#[cfg(feature = "widgets")]
pub(crate) fn zoned_date_picker(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    kit: &InputsKit,
) -> Stateful<Div> {
    DatePicker::new(&kit.zoned_date)
        .placeholder("Select a date")
        .info(
            ui,
            ZONED_DATE_PICKER,
            info::inputs_kit::zoned_date_picker(cx.theme(), &format!("UTC+{ZONE_HOURS}")),
        )
}
