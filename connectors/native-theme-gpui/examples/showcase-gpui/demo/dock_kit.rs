//! The Layout page's `DockArea`: its tab variants, its overflow button, its
//! tabs' close buttons and the bottom dock beneath the side docks.

use std::{rc::Rc, sync::Arc};

use gpui::{
    App, ClickEvent, Context, Div, Entity, EventEmitter, FocusHandle, Focusable, IntoElement,
    Pixels, Render, SharedString, Stateful, Window, div, prelude::*, px,
};
use gpui_component::{
    ActiveTheme,
    dock::{
        BasePanel, BasePanelView, DockArea, DockLayout, DockPlacement, DockSkin, Panel, PanelEvent,
        panel_handle,
    },
    tab::TabVariant,
};

use crate::info::{self, InfoExt, InfoRegistry};
use crate::support::NativeStyled as _;

/// The id and debug selector of the sample, the id of the `DockArea` inside
/// it, and the ids of the controls above it.
pub(crate) const DOCK: &str = "layout-dock";
const DOCK_AREA: &str = "layout-dock-area";
pub(crate) const DOCK_RESTORE: &str = "layout-dock-restore";

/// The tab variants the sample can draw its tab bars in, as `(label,
/// variant)`: every `TabVariant` (tab/tab.rs, `TabVariant`), which
/// `DockSkin::set_tab_variant` hands every tab bar of the area (dock/mod.rs,
/// `DockSkin::set_tab_variant`).
pub(crate) const VARIANTS: [(&str, TabVariant); 6] = [
    ("Tab", TabVariant::Tab),
    ("Outline", TabVariant::Outline),
    ("Pill", TabVariant::Pill),
    ("Segmented", TabVariant::Segmented),
    ("Underline", TabVariant::Underline),
    ("Folder", TabVariant::Folder),
];

/// The panels of the centre, one tab group: nine, so that its tabs are wider
/// than the centre at the showcase's window size and its tab bar shows the
/// overflow button (tab/tab_bar.rs, `menu_when_overflowing`). The first stays
/// open, as it has no close button; the others can be closed.
pub(crate) const CENTRE_PANELS: [&str; 9] = [
    "Overview",
    "Colours",
    "Fonts",
    "Spacing",
    "Icons",
    "Widgets",
    "Motion",
    "Accessibility",
    "Platform facts",
];

/// The left dock's one panel and the right dock's.
pub(crate) const LEFT_PANEL: &str = "Files";
pub(crate) const RIGHT_PANEL: &str = "Outline";

/// The bottom dock's panels, one tab group. None can be closed or zoomed, so
/// its tab bar holds no control after its tabs but those of the docks.
pub(crate) const BOTTOM_PANELS: [&str; 2] = ["Terminal", "Problems"];

/// The sample's height: the showcase's own, as the theme states no dock.
/// Room for the bottom dock at the size a new dock takes, gpui-base's
/// `PANEL_MIN_SIZE` twice (dock/dock_area.rs, `DockArea::set_dock`), and a
/// centre above it taller than the least it keeps, `PANEL_MIN_SIZE`
/// (dock/dock_area.rs, `DockArea::center_min_size`).
const DOCK_HEIGHT: Pixels = px(360.);

/// One panel of the sample: its name, which its tab or title shows, over a
/// line of text naming it.
struct SamplePanel {
    name: &'static str,
    /// Whether the user can close it, and make it fill the area.
    closable: bool,
    zoomable: bool,
    focus: FocusHandle,
}

impl BasePanel for SamplePanel {
    fn panel_name(&self) -> &'static str {
        self.name
    }

    fn closable(&self, _: &App) -> bool {
        self.closable
    }

    fn zoomable(&self, _: &App) -> bool {
        self.zoomable
    }
}

impl Panel for SamplePanel {
    // The tab's label, which the overflow button's menu reads too.
    fn tab_name(&self, _: &App) -> Option<SharedString> {
        Some(self.name.into())
    }

    fn title(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.name
    }
}

impl EventEmitter<PanelEvent> for SamplePanel {}

impl Focusable for SamplePanel {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for SamplePanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .track_focus(&self.focus)
            .size_full()
            .text_color(cx.theme().muted_foreground)
            .child(self.name)
    }
}

/// The panel `name` as a tab group takes it.
fn panel(
    name: &'static str,
    closable: bool,
    zoomable: bool,
    cx: &mut App,
) -> Arc<dyn BasePanelView> {
    panel_handle(cx.new(|cx| SamplePanel {
        name,
        closable,
        zoomable,
        focus: cx.focus_handle(),
    }))
}

/// A tab group of `panels`.
fn tabs(panels: impl IntoIterator<Item = Arc<dyn BasePanelView>>, cx: &App) -> DockLayout {
    panels
        .into_iter()
        .fold(DockLayout::tabs(), |tabs, panel| tabs.panel_view(panel, cx))
}

/// The centre's tab group, every panel of it open.
fn centre(cx: &mut App) -> DockLayout {
    let panels: Vec<_> = CENTRE_PANELS
        .into_iter()
        .enumerate()
        .map(|(ix, name)| panel(name, ix > 0, true, cx))
        .collect();
    tabs(panels, cx)
}

/// Fill the centre and the three docks of `area` with the panels each starts
/// with, new ones. The area knows a panel it holds only by its id
/// (dock/dock_area.rs, `DockArea::set_center`), so all four are filled
/// together: a panel dragged from one to another would else stay where it
/// was dragged, beside the new one or lost with the region it left. A dock
/// keeps its size, and stays folded.
fn fill_regions(area: &Entity<DockArea>, window: &mut Window, cx: &mut App) {
    let centre = centre(cx);
    let left = tabs([panel(LEFT_PANEL, false, true, cx)], cx);
    let right = tabs([panel(RIGHT_PANEL, false, true, cx)], cx);
    let bottom = BOTTOM_PANELS.map(|name| panel(name, false, false, cx));
    let bottom = tabs(bottom, cx);
    area.update(cx, |area, cx| {
        area.set_center(centre, window, cx);
        area.set_dock(DockPlacement::Left, left, window, cx);
        area.set_dock(DockPlacement::Right, right, window, cx);
        area.set_dock(DockPlacement::Bottom, bottom, window, cx);
    });
}

/// What the sample keeps: its `DockArea`, the gpui-component skin its
/// settings are changed through, and what each setting is.
pub(crate) struct DockKit {
    area: Entity<DockArea>,
    skin: Rc<DockSkin>,
    /// The index in [`VARIANTS`] of the variant its tab bars are drawn in.
    variant: usize,
    /// Whether the bottom dock spans the area beneath the side docks.
    spans_sides: bool,
    /// Whether the tabs that can be closed show a close button.
    close_buttons: bool,
}

impl DockKit {
    /// The area in the first of [`VARIANTS`], upstream's default, each dock at
    /// the size a new dock takes, its bottom dock beneath the side docks and
    /// its close buttons shown. Under the theme-drawn widgets the connector's
    /// `widgets::DockSkin` wears gpui-component's, so the splits take the
    /// theme's splitter; without them, gpui-component's skin alone.
    pub(crate) fn new(window: &mut Window, cx: &mut App) -> Self {
        #[cfg(feature = "widgets")]
        let (area, skin) =
            native_theme_gpui::widgets::DockSkin::dock_area(DOCK_AREA, None, window, cx);
        #[cfg(not(feature = "widgets"))]
        let (area, skin) = DockSkin::dock_area(DOCK_AREA, None, window, cx);
        let (spans_sides, close_buttons) = (true, true);
        skin.set_close_button_visible(close_buttons, cx);
        fill_regions(&area, window, cx);
        area.update(cx, |area, cx| {
            area.set_bottom_dock_spans_sides(spans_sides, cx)
        });
        Self {
            area,
            skin,
            variant: 0,
            spans_sides,
            close_buttons,
        }
    }

    pub(crate) fn variant(&self) -> usize {
        self.variant
    }

    pub(crate) fn spans_sides(&self) -> bool {
        self.spans_sides
    }

    pub(crate) fn close_buttons(&self) -> bool {
        self.close_buttons
    }

    /// Draw every tab bar in the variant at `ix` of [`VARIANTS`].
    pub(crate) fn set_variant(&mut self, ix: usize, cx: &mut App) {
        if let Some((_, variant)) = VARIANTS.get(ix) {
            self.variant = ix;
            self.skin.set_tab_variant(*variant, cx);
        }
    }

    pub(crate) fn set_spans_sides(&mut self, spans: bool, cx: &mut App) {
        self.spans_sides = spans;
        self.area
            .update(cx, |area, cx| area.set_bottom_dock_spans_sides(spans, cx));
    }

    pub(crate) fn set_close_buttons(&mut self, visible: bool, cx: &mut App) {
        self.close_buttons = visible;
        self.skin.set_close_button_visible(visible, cx);
    }

    /// Whether the area itself has its bottom dock beneath the side docks,
    /// for a self-test.
    #[cfg(test)]
    pub(crate) fn area_spans_sides(&self, cx: &App) -> bool {
        self.area.read(cx).bottom_dock_spans_sides()
    }

    /// The names of the panels in `region`, for a self-test.
    #[cfg(test)]
    pub(crate) fn names(&self, region: DockPlacement, cx: &App) -> Vec<&'static str> {
        let area = self.area.read(cx);
        area.layout(region)
            .into_iter()
            .flat_map(|tree| tree.panels())
            .filter_map(|id| area.panel(id))
            .map(|panel| panel.panel_name(cx))
            .collect()
    }

    /// Move the panel `name` from `from` to the end of `to`'s first tab
    /// group, as a drag of its tab there does, for a self-test.
    #[cfg(test)]
    pub(crate) fn move_panel(
        &self,
        name: &str,
        [from, to]: [DockPlacement; 2],
        window: &mut Window,
        cx: &mut App,
    ) {
        self.area.update(cx, |area, cx| {
            let dragged = area.layout(from).and_then(|tree| {
                tree.panels()
                    .filter_map(|id| area.panel(id))
                    .find(|panel| panel.panel_name(cx) == name)
                    .cloned()
            });
            if let Some(dragged) = dragged {
                area.add_panel_view(dragged, to, None, window, cx);
            }
        });
    }
}

/// The button above the sample that puts every panel back where it started.
pub(crate) fn restore_button(ui: &Entity<InfoRegistry>, cx: &App, kit: &DockKit) -> Stateful<Div> {
    let area = kit.area.clone();
    super::action_button(
        ui,
        cx,
        DOCK_RESTORE,
        "Open every panel",
        "puts the panels of the DockArea below back where each was at the start, those closed or dragged elsewhere since too; a dock keeps its size, and stays folded",
        move |_: &ClickEvent, window, cx| fill_regions(&area, window, cx),
    )
}

/// The sample, [`DOCK_HEIGHT`] tall and as wide as the page, in the
/// showcase's frame. The area draws its panels, tabs and buttons itself, so
/// it reports for them.
pub(crate) fn dock_area(ui: &Entity<InfoRegistry>, cx: &App, kit: &DockKit) -> Stateful<Div> {
    let variant = VARIANTS
        .get(kit.variant)
        .map_or(TabVariant::Tab, |(_, variant)| *variant);
    let label = VARIANTS.get(kit.variant).map_or("Tab", |(label, _)| *label);
    div()
        .h(DOCK_HEIGHT)
        .w_full()
        .demo_frame(cx)
        .child(kit.area.clone())
        .info(
            ui,
            DOCK,
            info::dock_kit::dock_area(
                cx.theme(),
                (label, variant),
                kit.spans_sides,
                kit.close_buttons,
            ),
        )
        .debug_selector(|| DOCK.into())
}
