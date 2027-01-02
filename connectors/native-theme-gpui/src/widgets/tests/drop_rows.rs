//! The rows of an open drop-down's list: the first one's own padding
//! (kde-more.md K982), a leading icon (K993, K1282) and the text of a row
//! whose theme states none (K862).

use std::time::Duration;

use gpui::{App, SharedString};
use gpui_component::IndexPath;
use gpui_component::searchable_list::{SearchableListItem, SearchableVec};
use native_theme::{
    Color, ComboBoxRule, Edges, IconPatch, ListRule, Paint, PartPatch, ResolvedTheme, TextPatch,
    ThemePatch,
};

use super::disabled_icons::{ink, inked_in};
use super::*;
use crate::widgets::{DropDown, DropDownState, EditableDropDown, drop_down_rows_unmapped};

mod marks;

const MAGENTA: Color = Color::rgb(1.0, 0.0, 1.0);

/// An item whose title's box the tests find by its name, under every theme.
#[derive(Clone)]
struct Named(&'static str);

impl SearchableListItem for Named {
    type Value = &'static str;

    fn title(&self) -> SharedString {
        self.0.into()
    }

    fn render(&self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let name = self.0;
        div().debug_selector(move || name.into()).child(name)
    }

    fn value(&self) -> &&'static str {
        &self.0
    }
}

/// Eleven titles: one more than kde-breeze's `combo_box.max_rows`.
const TITLES: [&str; 11] = [
    "row-0", "row-1", "row-2", "row-3", "row-4", "row-5", "row-6", "row-7", "row-8", "row-9",
    "row-10",
];

/// A window under `r` with a drop-down of [`TITLES`], its list open, the
/// row titled `icon` with an icon before its text.
fn opened<'a>(
    cx: &'a mut TestAppContext,
    r: &ResolvedTheme,
    icon: Option<&'static str>,
) -> &'a mut VisualTestContext {
    let cx = window_with_preset_resolved(
        cx,
        r,
        Box::new(move |window, cx| {
            let state = window.use_keyed_state("dd-state", cx, |window, cx| {
                let items = SearchableVec::new(TITLES.map(Named).to_vec());
                DropDownState::new(items, vec![IndexPath::default()], window, cx)
            });
            let field = DropDown::new(&state)
                .id("dd")
                .row_icon(move |item| (Some(item.0) == icon).then(|| ink().into()));
            div().w(px(200.)).child(field).into_any_element()
        }),
    );
    settle(cx);
    let field = bounds(cx, "dd");
    cx.simulate_click(centre(field), Modifiers::default());
    settle(cx);
    cx
}

/// Draws, lets every fade end, and draws again.
fn settle(cx: &mut VisualTestContext) {
    cx.run_until_parked();
    redraw(cx);
    cx.executor().advance_clock(Duration::from_millis(1000));
    cx.update(|window, cx| window.simulate_next_frame(cx));
    cx.run_until_parked();
    redraw(cx);
}

/// How far the second title lies below the first, and the third below it.
fn steps(cx: &mut VisualTestContext) -> [f32; 2] {
    let [first, second, third] = ["row-0", "row-1", "row-2"].map(|row| bounds(cx, row).top());
    [second - first, third - second].map(f32::from)
}

fn height(cx: &mut VisualTestContext, name: &'static str) -> f32 {
    f32::from(bounds(cx, name).size.height)
}

/// A theme that states `combo_box.first_row_padding` lays the first row by
/// it and the others by `combo_box.row_padding`; one that states neither
/// lays every row alike. Without the field read, or with one height for all
/// rows, the first step is the second's.
#[gpui::test]
fn the_first_row_has_its_own_padding(cx: &mut TestAppContext) {
    let mut r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    assert_eq!(r.combo_box.first_row_padding, None, "a silent theme");
    let [first, second] = steps(opened(&mut cx.clone(), &r, None));
    assert_eq!(first, second, "rows of one height");

    r.combo_box.row_padding = Some(Edges::all(20.0));
    r.combo_box.first_row_padding = Some(Edges::new(20.0, 20.0, 40.0, 20.0));
    let [first, second] = steps(opened(cx, &r, None));
    assert_eq!(first - second, 20.0, "the first row's own");
}

/// K993, K1282: a row with an icon is 32 high and the first 33, those
/// without one 30 and 31; the icon 16 wide, 3 from the row's edge and 6
/// before the text; the list as high as its first ten rows. Without the
/// icon's room the list cuts the tenth row.
#[gpui::test]
fn a_rows_icon_is_k1282s(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    for (with, heights, panel) in [
        (Some("row-0"), [33.0, 30.0, 30.0], 303.0),
        (Some("row-1"), [31.0, 32.0, 30.0], 303.0),
        (None, [31.0, 30.0, 30.0], 301.0),
    ] {
        let mut app = cx.clone();
        let cx = opened(&mut app, &r, with);
        let rows = [
            "native-drop-row-0-0",
            "native-drop-row-0-1",
            "native-drop-row-0-2",
        ];
        assert_eq!(rows.map(|row| height(cx, row)), heights, "{with:?}");
        assert_eq!(height(cx, "native-drop-down-panel"), panel, "{with:?}");
        let Some(title) = with else {
            assert!(cx.debug_bounds("native-drop-row-icon").is_none());
            continue;
        };
        let row = bounds(cx, if title == "row-0" { rows[0] } else { rows[1] });
        let icon = bounds(cx, "native-drop-row-icon");
        assert_eq!(f32::from(icon.size.width), 16.0, "{title}");
        assert_eq!(f32::from(icon.left() - row.left()), 3.0, "{title}");
        let text = bounds(cx, title);
        assert_eq!(f32::from(text.left() - icon.right()), 6.0, "{title}");
    }
}

/// K1282: the list of an editable combo box has its rows' icons as a plain
/// one's: the row 32 high, the icon 16 wide, 3 from the row's edge and 6
/// before the text. Without `EditableDropDown`'s `row_icon` its rows have
/// none.
#[gpui::test]
fn an_editable_ones_rows_have_icons(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(|window, cx| {
            let state = window.use_keyed_state("dd-state", cx, |window, cx| {
                let items = SearchableVec::new(TITLES.map(Named).to_vec());
                DropDownState::new(items, vec![IndexPath::default()], window, cx)
            });
            let input = window.use_keyed_state("dd-input", cx, |window, cx| {
                gpui_component::input::InputState::new(window, cx)
            });
            let field = EditableDropDown::new(&state, &input)
                .id("dd")
                .row_icon(|item| (item.0 == "row-1").then(|| ink().into()));
            div().w(px(200.)).child(field).into_any_element()
        }),
    );
    settle(cx);
    let arrow = bounds(cx, "dd-arrow");
    cx.simulate_click(centre(arrow), Modifiers::default());
    settle(cx);
    let row = bounds(cx, "native-drop-row-0-1");
    assert_eq!(f32::from(row.size.height), 32.0);
    assert_eq!(height(cx, "native-drop-row-0-2"), 30.0, "one without");
    let icon = bounds(cx, "native-drop-row-icon");
    assert_eq!(f32::from(icon.size.width), 16.0);
    assert_eq!(f32::from(icon.left() - row.left()), 3.0);
    let text = bounds(cx, "row-1");
    assert_eq!(f32::from(text.left() - icon.right()), 6.0);
}

/// The icon is painted in `combo_box.item_icon`'s colour where a theme
/// states one, over `list.item_icon`'s, whether its rows are the list's own
/// or `combo_box.item`'s; where the theme states nothing of a drop-down's
/// icon, the icon is the list row's.
#[gpui::test]
fn a_rows_icon_is_the_combo_boxs_else_the_lists(cx: &mut TestAppContext) {
    for preset in [Preset::Material3, Preset::KdeBreeze] {
        let mut r = preset_resolved(preset, &ThemeContext::light());
        let icon = IconPatch::new().color(MAGENTA);
        r.apply_patch(&ThemePatch::new().combo_box(ComboBoxRule::new().item_icon(icon)));
        let mut app = cx.clone();
        let cx = opened(&mut app, &r, Some("row-1"));
        let painted = inked_in(cx, "native-drop-row-icon");
        assert_eq!(rgba8(painted), rgba8(crate::hsla(MAGENTA)), "{preset:?}");
    }
    let r = preset_resolved(Preset::Material3, &ThemeContext::light());
    let cx = opened(cx, &r, Some("row-1"));
    assert!(cx.debug_bounds("native-drop-row-icon").is_none());
    assert!(cx.debug_bounds("native-list-row-icon").is_some());
}

/// K862: a row drawn from `combo_box.item` whose text the theme leaves
/// unstated is not lettered as a list view's: a list text of another size
/// leaves its height as it was, and what is unstated is named. Lettered in
/// `list.item_label`, the row grows with it.
#[gpui::test]
fn a_rows_text_is_no_list_views(cx: &mut TestAppContext) {
    let mut r = preset_resolved(Preset::Material3, &ThemeContext::light());
    assert!(
        r.combo_box.item_label(WidgetState::NONE).stated.is_empty(),
        "precondition: no text of the drop-down's own"
    );
    assert_eq!(drop_down_rows_unmapped(&r), [], "the rows are the list's");
    let item = PartPatch::new().fill(Paint::Solid(MAGENTA));
    r.apply_patch(&ThemePatch::new().combo_box(ComboBoxRule::new().item(item)));
    let homes: Vec<_> = drop_down_rows_unmapped(&r)
        .iter()
        .map(crate::Unmapped::home)
        .collect();
    assert_eq!(
        homes,
        [
            "combo_box.item_label(NONE).color",
            "combo_box.item_label(SELECTED).color",
            "combo_box.item_label",
        ]
    );
    let row = "native-drop-row-0-1";
    let before = height(opened(&mut cx.clone(), &r, None), row);
    let label = TextPatch::new().size_px(60.0).line_height(80.0);
    r.apply_patch(&ThemePatch::new().list(ListRule::new().item_label(label)));
    assert_eq!(height(opened(cx, &r, None), row), before);
}

/// Every preset that states a drop-down's rows states their text.
#[test]
fn every_preset_letters_its_own_rows() {
    for &preset in Preset::ALL {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let r = preset_resolved(preset, &ctx);
            assert_eq!(drop_down_rows_unmapped(&r), [], "{preset:?}");
        }
    }
}
