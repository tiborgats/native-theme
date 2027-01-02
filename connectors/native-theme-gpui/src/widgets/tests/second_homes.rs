//! What a widget draws where the theme states nothing at the home it reads
//! first and another of its homes stands in, as v0.8.2's showcase drew it: a
//! toolbar's button, a menu bar's title and a flat button that is on, under
//! the presets that state none (the macOS ones, material-3, windows-11 of the
//! last); and where no home states it, gpui-component's own: a list's row
//! under ios-13 and a drop-down's field under the macOS presets.

use gpui::Modifiers;
use gpui_component::IndexPath;
use gpui_component::searchable_list::{SearchableListItem, SearchableVec};
use native_theme::{ButtonQuery, ButtonVariant, PartStated, PartStyle, ResolvedTheme, WidgetState};

use super::button::settle;
use super::scene_read::scene_quads;
use super::*;
use crate::widgets::{Button, ButtonLook, DropDown, DropDownState, ListRow, MenuBar, MenuItem};

/// A list's row under ios-13, which states no padding of it, keeps the
/// `px_3` of gpui-component's `ListItem` at its sides; under the macOS
/// presets its stated 18.
#[gpui::test]
fn a_rows_text_keeps_gpui_components_side_padding(cx: &mut TestAppContext) {
    for (preset, stated, inset) in [
        (Preset::Ios13, None, 12.0),
        (Preset::MacosMonterey, Some(18.0), 18.0),
        (Preset::MacosTahoe, Some(18.0), 18.0),
        (Preset::MacosGoldenGate, Some(18.0), 18.0),
    ] {
        let r = preset_resolved(preset, &ThemeContext::light());
        let [_, right, _, left] = crate::padding_of(&r.list.row(WidgetState::NONE));
        assert_eq!((left, right), (stated, stated), "precondition: {preset:?}");
        let mut app = cx.clone();
        let cx = window_with_preset_resolved(
            &mut app,
            &r,
            Box::new(|_, _| {
                let text = div().debug_selector(|| "text".into()).w_full().child("One");
                div()
                    .debug_selector(|| "row".into())
                    .w(px(160.))
                    .child(ListRow::new("one").child(text))
                    .into_any_element()
            }),
        );
        redraw(cx);
        let (row, text) = (bounds(cx, "row"), bounds(cx, "text"));
        assert_eq!(text.left() - row.left(), px(inset), "{preset:?}");
        assert_eq!(row.right() - text.right(), px(inset), "{preset:?}");
    }
}

/// A list's row under a preset that states no padding above and below it
/// keeps the `py_1` of gpui-component's `ListItem` round its line: under
/// material-3 28 high; and a side the theme states is the theme's.
#[gpui::test]
fn a_row_keeps_gpui_components_padding_above_and_below(cx: &mut TestAppContext) {
    use native_theme::{Edges, ListRule, PartPatch, ThemePatch};
    let plain = preset_resolved(Preset::Material3, &ThemeContext::light());
    let part = plain.list.row(WidgetState::NONE);
    let [top, _, bottom, _] = crate::padding_of(&part);
    assert_eq!((top, bottom), (None, None), "precondition");
    assert_eq!(part.min_size[1], None, "precondition");
    let mut stated = plain.clone();
    let row = PartPatch::new().padding(Edges::new(1.0, 2.0, 3.0, 5.0));
    stated.apply_patch(&ThemePatch::new().list(ListRule::new().row(row)));
    for (r, above, high) in [(plain, 4.0, 28.0), (stated, 1.0, 24.0)] {
        let mut app = cx.clone();
        let cx = window_with_preset_resolved(
            &mut app,
            &r,
            Box::new(|_, _| {
                let text = div().debug_selector(|| "text".into()).child("One");
                div()
                    .w(px(160.))
                    .child(
                        div()
                            .debug_selector(|| "row".into())
                            .child(ListRow::new("one").child(text)),
                    )
                    .into_any_element()
            }),
        );
        redraw(cx);
        let (row, text) = (bounds(cx, "row"), bounds(cx, "text"));
        assert_eq!(text.top() - row.top(), px(above));
        assert_eq!(row.size.height, px(high));
    }
}

/// A drop-down's arrow under the macOS presets, which state the field's
/// padding on every side but the trailing one, ends where gpui-component's
/// `Select` ends its own: 10 from the line's inner edge.
#[gpui::test]
fn a_drop_downs_arrow_keeps_gpui_components_trailing_padding(cx: &mut TestAppContext) {
    for preset in [
        Preset::MacosTahoe,
        Preset::MacosMonterey,
        Preset::MacosGoldenGate,
    ] {
        let r = preset_resolved(preset, &ThemeContext::light());
        let part = r.combo_box.field(WidgetState::NONE);
        let [top, right, bottom, left] = crate::padding_of(&part);
        assert!(
            right.is_none() && [top, bottom, left].iter().all(Option::is_some),
            "precondition: {preset:?}"
        );
        assert_eq!(
            r.combo_box.arrow_area_width, None,
            "precondition: {preset:?}"
        );
        let line = crate::stroke_width_of(&part).unwrap_or_default();
        let mut app = cx.clone();
        let cx = window_with_preset_resolved(
            &mut app,
            &r,
            Box::new(|window, cx| {
                let state = window.use_keyed_state("dd-state", cx, |window, cx| {
                    let items = SearchableVec::new(vec!["One", "Two"]);
                    DropDownState::new(items, vec![IndexPath::default()], window, cx)
                });
                div()
                    .w(px(150.))
                    .child(DropDown::new(&state).id("dd"))
                    .into_any_element()
            }),
        );
        redraw(cx);
        let (field, arrow) = (bounds(cx, "dd"), bounds(cx, "dd-arrow"));
        assert_eq!(field.right() - arrow.right(), px(10. + line), "{preset:?}");
    }
}

/// A drop-down's open list under ios-13, which states no `combo_box.list`
/// and no padding of `popover.panel`, keeps gpui-component's `Select`'s own:
/// 4 round the rows, and beside a row's text 7, so that it stands under the
/// field's (11 from the edge), where `list.row` states none either, as it
/// does not there, else its own, here 18.
#[gpui::test]
fn a_drop_downs_list_keeps_gpui_components_padding(cx: &mut TestAppContext) {
    use native_theme::{Edges, ListRule, PartPatch, ThemePatch};
    #[derive(Clone)]
    struct Item;

    impl SearchableListItem for Item {
        type Value = ();

        fn title(&self) -> SharedString {
            "One".into()
        }

        fn render(&self, _: &mut Window, _: &mut App) -> impl IntoElement {
            div().debug_selector(|| "text".into()).child("One")
        }

        fn value(&self) -> &Self::Value {
            &()
        }
    }

    for (stated, side) in [(None, 7.0), (Some(18.0), 18.0)] {
        let mut r = preset_resolved(Preset::Ios13, &ThemeContext::light());
        assert!(
            r.combo_box.list(WidgetState::NONE).stated.is_empty(),
            "precondition"
        );
        assert_eq!(
            crate::padding_of(&r.popover.panel),
            [None; 4],
            "precondition"
        );
        if let Some(side) = stated {
            let row = PartPatch::new().padding(Edges::new(4.0, side, 4.0, side));
            r.apply_patch(&ThemePatch::new().list(ListRule::new().row(row)));
        }
        let line = crate::stroke_width_of(&r.popover.panel).unwrap_or_default();
        let mut app = cx.clone();
        let cx = window_with_preset_resolved(
            &mut app,
            &r,
            Box::new(|window, cx| {
                let state = window.use_keyed_state("dd-state", cx, |window, cx| {
                    DropDownState::new(SearchableVec::new(vec![Item]), vec![], window, cx)
                });
                div()
                    .w(px(150.))
                    .child(DropDown::new(&state).id("dd"))
                    .into_any_element()
            }),
        );
        redraw(cx);
        let field = bounds(cx, "dd");
        cx.simulate_click(field.center(), Modifiers::default());
        settle(cx);
        let (panel, rows) = (
            bounds(cx, "native-drop-down-panel"),
            bounds(cx, "native-drop-down-rows"),
        );
        assert_eq!(rows.left() - panel.left(), px(4. + line), "{stated:?}");
        assert_eq!(rows.top() - panel.top(), px(4. + line), "{stated:?}");
        assert_eq!(panel.right() - rows.right(), px(4. + line), "{stated:?}");
        let text = bounds(cx, "text");
        assert_eq!(text.left() - rows.left(), px(side), "{stated:?}");
    }
}

/// The presets that state no padding above or below a toolbar's button, nor
/// any of a menu bar's title.
const SILENT: &[Preset] = &[
    Preset::MacosMonterey,
    Preset::MacosTahoe,
    Preset::MacosGoldenGate,
    Preset::Material3,
];

/// The themes of `presets` in both schemes.
fn themes(presets: &[Preset]) -> impl Iterator<Item = (String, ResolvedTheme)> {
    presets.iter().flat_map(|&preset| {
        [ThemeContext::light(), ThemeContext::dark()].map(|ctx| {
            let at = format!("{preset:?} {:?}", ctx.scheme);
            (at, preset_resolved(preset, &ctx))
        })
    })
}

fn sides(part: &PartStyle) -> [f32; 4] {
    crate::padding_of(part).map(Option::unwrap_or_default)
}

/// Each fill painted over the whole of `b`, or of what its line, 1 px,
/// leaves of it.
fn fills(cx: &mut VisualTestContext, b: Bounds<Pixels>) -> Vec<Hsla> {
    cx.update(|window, _| {
        let inner = b.inset(px(1.)).scale(window.scale_factor());
        let b = b.scale(window.scale_factor());
        scene_quads(window)
            .into_iter()
            .filter(|q| q.bounds == b || q.bounds == inner)
            .filter_map(|q| q.background.as_solid())
            .collect()
    })
}

fn same(a: Hsla, b: Hsla) -> bool {
    let (a, b) = (a.to_rgb(), b.to_rgb());
    [(a.r, b.r), (a.g, b.g), (a.b, b.b), (a.a, b.a)]
        .iter()
        .all(|(a, b)| (a - b).abs() < 1.0 / 512.0)
}

/// The presets, light, that state no room for a toolbar's button: no
/// padding and no least size.
pub(super) fn roomless() -> Vec<(Preset, ResolvedTheme)> {
    let mut found = Vec::new();
    for &preset in Preset::ALL {
        let r = preset_resolved(preset, &ThemeContext::light());
        let tool = r.toolbar.button(WidgetState::NONE);
        let padded = crate::padding_of(&tool).iter().any(Option::is_some);
        if !padded && tool.min_size.iter().all(Option::is_none) {
            found.push((preset, r));
        }
    }
    assert!(!found.is_empty(), "precondition: a theme states none");
    found
}

/// A toolbar's button with an icon is its icon in the push button's
/// padding, rounded by its corners, on each side where the theme states none
/// of `toolbar.button`, and at least as high as the theme states one: 72 x 44
/// round material-3's 24 px icon, 36 x 36 under macos-tahoe, whose 8 to the
/// left and right are the tool button's own, as macOS' 0 above and below
/// (macos-rows.md MAC-57.16). The padding lies inside the tool
/// button's own line, which macos-golden-gate alone states
/// (measured/macos-rows.md MAC-57.17); beside the icon it counts only where
/// the theme states no `toolbar.image_button_width` (MAC-60.59).
#[gpui::test]
fn a_tool_button_is_padded_and_rounded_as_a_push_button(cx: &mut TestAppContext) {
    for (at, r) in themes(SILENT) {
        let tool = r.toolbar.button(WidgetState::NONE);
        let own = crate::padding_of(&tool);
        let [above, _, below, _] = own;
        let stated = at.starts_with("Macos").then_some(0.0);
        assert_eq!([above, below], [stated; 2], "precondition: {at}");
        let push = r.button.body(WidgetState::NONE);
        let look = ButtonLook::of(&r, ButtonQuery::default(), true).expect("the button maps");
        let rounded = if tool.stated.contains(PartStated::CORNERS) {
            &tool
        } else {
            &push
        };
        for part in [&look.body.rest, &look.body.hovered, &look.body.pressed] {
            assert_eq!(part.corners, rounded.corners, "{at}");
            assert!(part.stated.contains(PartStated::CORNERS), "{at}");
        }
        let mut app = cx.clone();
        let cx = window_with_preset_resolved(
            &mut app,
            &r,
            Box::new(|_, _| {
                let button = Button::new("tool")
                    .toolbar()
                    .icon(gpui_component::IconName::Close);
                div().flex().child(button).into_any_element()
            }),
        );
        redraw(cx);
        let icon = look
            .icon_size
            .unwrap_or_else(|| cx.update(|window, _| window.rem_size()));
        let line = crate::stroke_sides(&tool, "toolbar.button")
            .expect("the line maps")
            .map(|sides| sides.map(|side| side.map_or(0.0, |(_, width)| width)));
        assert_eq!(
            line.is_some(),
            at.starts_with("MacosGoldenGate"),
            "precondition: {at}"
        );
        let line = line.unwrap_or_default();
        let [top, right, bottom, left]: [f32; 4] =
            std::array::from_fn(|side| own[side].unwrap_or(sides(&push)[side]) + line[side]);
        let size = bounds(cx, "tool").size;
        let least = px(tool.min_size[1].unwrap_or_default());
        let want = gpui::size(
            r.toolbar
                .image_button_width
                .map_or(icon + px(left + right), px),
            (icon + px(top + bottom)).max(least),
        );
        assert_eq!(size, want, "{at}");
        let known = [
            ("MacosMonterey", 40., 22.),
            ("MacosTahoe", 36., 36.),
            ("MacosGoldenGate", 36., 36.),
            ("Material3", 72., 44.),
        ]
        .into_iter()
        .find(|(preset, _, _)| at.starts_with(preset));
        if let Some((_, w, h)) = known {
            assert_eq!(size, gpui::size(px(w), px(h)), "{at}");
        }
    }
}

/// Themes that state no look of a menu bar's title, in both schemes:
/// [`SILENT`]'s, ios-13's and, named "Padded", macos-tahoe's with a title's
/// padding alone patched in.
fn title_themes() -> impl Iterator<Item = (String, ResolvedTheme)> {
    use native_theme::{Edges, MenuBarRule, PartPatch, ThemePatch};
    let padded = themes(&[Preset::MacosTahoe]).map(|(at, mut r)| {
        let title = PartPatch::new().padding(Edges::new(4.0, 8.0, 4.0, 8.0));
        r.apply_patch(&ThemePatch::new().menu_bar(MenuBarRule::new().item(title)));
        (format!("Padded {at}"), r)
    });
    themes(SILENT).chain(themes(&[Preset::Ios13])).chain(padded)
}

/// A window of a menu bar of one title, "File".
fn title_window<'a>(
    app: &'a mut TestAppContext,
    r: &ResolvedTheme,
    disabled: bool,
) -> &'a mut VisualTestContext {
    let cx = window_with_preset_resolved(
        app,
        r,
        Box::new(move |window, cx| {
            let bar = window.use_keyed_state("bar", cx, |_, cx| {
                MenuBar::of(Vec::new(), cx)
                    .menu("File", |b| b.item(MenuItem::new("Quit")))
                    .disabled(disabled)
            });
            div().flex().child(bar).into_any_element()
        }),
    );
    let away = gpui::point(px(300.), px(300.));
    cx.simulate_mouse_move(away, None, Modifiers::default());
    redraw(cx);
    cx
}

/// The text colour of the title "File" of [`title_window`]: its glyphs'.
#[cfg(feature = "gpui-fast")]
fn title_text(cx: &mut VisualTestContext) -> Vec<Hsla> {
    let label = bounds(cx, "native-menu-title-label");
    cx.update(|window, _| {
        let b = label.scale(window.scale_factor());
        // The test font's baseline may lie a little below the line.
        let b = Bounds::new(b.origin, gpui::size(b.size.width, b.size.height * 1.25));
        super::scene_read::scene_glyphs(window)
            .into_iter()
            .filter(|(glyph, _)| b.contains(&glyph.center()))
            .map(|(_, colour)| colour)
            .collect()
    })
}

/// Where the theme states no look of a menu bar's title in any state, the
/// title is lettered as a menu's row at each: at rest, under the pointer and
/// disabled, there dimmed as the row is; open, where no preset states a
/// row's, as at rest. GPUI Fast only.
#[cfg(feature = "gpui-fast")]
#[gpui::test]
fn a_menu_title_is_lettered_as_a_menu_row(cx: &mut TestAppContext) {
    for (at, r) in title_themes() {
        let lettered = |cx: &TestAppContext| {
            TestAppContext::build_with_text_system(
                cx.dispatcher.clone(),
                None,
                std::sync::Arc::new(super::scene_read::PaintedGlyphs),
            )
        };
        let row = |state| crate::text_color_of(&r.menu.item_label(state)).expect("a row's text");
        let check = |cx: &mut VisualTestContext, want: Hsla, what: &str| {
            let drawn = title_text(cx);
            assert!(!drawn.is_empty(), "{at}, {what}: no text");
            assert!(
                drawn.iter().all(|c| same(*c, want)),
                "{at}, {what}: {drawn:?}, want {want:?}"
            );
        };
        let mut app = lettered(cx);
        let cx_on = title_window(&mut app, &r, false);
        check(cx_on, row(WidgetState::NONE), "at rest");
        let title = bounds(cx_on, "native-menu-title-0");
        cx_on.simulate_mouse_move(centre(title), None, Modifiers::default());
        redraw(cx_on);
        check(cx_on, row(WidgetState::HOVER), "under the pointer");
        cx_on.simulate_click(centre(title), Modifiers::default());
        redraw(cx_on);
        check(cx_on, row(WidgetState::NONE), "open");
        app.update(|cx| cx.quit());

        let mut app = lettered(cx);
        let cx_off = title_window(&mut app, &r, true);
        let (off, rest) = (row(WidgetState::DISABLED), row(WidgetState::NONE));
        let off = if off == rest {
            off.opacity(r.colors.disabled_opacity)
        } else {
            off
        };
        check(cx_off, off, "disabled");
        let title = bounds(cx_off, "native-menu-title-0");
        cx_off.simulate_mouse_move(centre(title), None, Modifiers::default());
        redraw(cx_off);
        check(cx_off, off, "disabled, under the pointer");
        let lit = r.menu.item(WidgetState::HOVER);
        if let Ok(Some(lit)) = crate::state_fill_of(&lit, "menu.item") {
            let drawn = fills(cx_off, title);
            assert!(!drawn.iter().any(|f| same(*f, lit)), "{at}: {drawn:?}");
        }
        app.update(|cx| cx.quit());
    }
}

/// A title's look is one source's as a whole: where the theme states any of
/// it, here the text's colour under the pointer alone, no menu row's fill
/// stands in for the rest, gpui-component's own does.
#[gpui::test]
fn a_title_with_a_look_of_its_own_takes_none_of_a_menu_rows(cx: &mut TestAppContext) {
    use native_theme::{Color, MenuBarRule, TextPatch, ThemePatch};
    let mut r = preset_resolved(Preset::Material3, &ThemeContext::light());
    let red = TextPatch::new().color(Color::rgb(0.9, 0.1, 0.1));
    let rule = MenuBarRule::new()
        .states(WidgetState::HOVER)
        .item_label(red);
    r.apply_patch(&ThemePatch::new().menu_bar(rule));
    let lit = crate::state_fill_of(&r.menu.item(WidgetState::HOVER), "menu.item");
    let lit = lit.ok().flatten().expect("material-3 states a row's fill");
    let own: Hsla = gpui::rgb(0x3050c0).into();
    let mut app = cx.clone();
    let cx = title_window(&mut app, &r, false);
    // The connector gives gpui-component the row's fill for its accent:
    // another one, so that the two are told apart.
    cx.update(|window, cx| {
        gpui_component::Theme::global_mut(cx).tokens.accent = own.into();
        window.refresh();
    });
    redraw(cx);
    let title = bounds(cx, "native-menu-title-0");
    cx.simulate_mouse_move(centre(title), None, Modifiers::default());
    redraw(cx);
    let drawn = fills(cx, title);
    assert!(drawn.iter().any(|f| same(*f, own)), "{drawn:?}");
    assert!(!drawn.iter().any(|f| same(*f, lit)), "{drawn:?}");
}

/// A menu bar's title has a menu row's padding on a side the theme states
/// none of for it and, where it states no look of a title, a hovered row's
/// fill in the row's corners under the pointer.
#[gpui::test]
fn a_menu_title_is_padded_and_lit_as_a_menu_row(cx: &mut TestAppContext) {
    for (at, r) in title_themes() {
        let look = PartStated::FILL | PartStated::STROKE | PartStated::CORNERS;
        for state in [WidgetState::NONE, WidgetState::HOVER, WidgetState::OPEN] {
            let title = r.menu_bar.item(state);
            assert!(!title.stated.intersects(look), "precondition: {at}");
        }
        let [_, own_right, _, own_left] = crate::padding_of(&r.menu_bar.item(WidgetState::NONE));
        let own = at.starts_with("Padded");
        assert_eq!(own_left.is_some(), own, "precondition: {at}");
        assert_eq!(own_right.is_some(), own, "precondition: {at}");
        let row = r.menu.item(WidgetState::NONE);
        let lit = r.menu.item(WidgetState::HOVER);
        let lit = crate::state_fill_of(&lit, "menu.item").ok().flatten();
        let mut app = cx.clone();
        let cx = title_window(&mut app, &r, false);
        let title = bounds(cx, "native-menu-title-0");
        let label = bounds(cx, "native-menu-title-label");
        let [_, right, _, left] = crate::padding_of(&row);
        // ios-13 states no menu row's padding: the title keeps the Kit's.
        let stated = !at.starts_with("Ios13");
        assert_eq!(left.is_some(), stated, "precondition: {at}");
        assert_eq!(right.is_some(), stated, "precondition: {at}");
        if let (Some(left), Some(right)) = (own_left.or(left), own_right.or(right)) {
            assert_eq!(label.left() - title.left(), px(left), "{at}");
            assert_eq!(title.right() - label.right(), px(right), "{at}");
        }
        cx.simulate_mouse_move(centre(title), None, Modifiers::default());
        redraw(cx);
        if let Some(lit) = lit {
            let drawn = fills(cx, title);
            assert!(drawn.iter().any(|f| same(*f, lit)), "{at}: {drawn:?}");
        }
        if let Some(radius) = crate::radius_of(&row) {
            let round = cx.update(|window, _| {
                let scale = window.scale_factor();
                let b = title.scale(scale);
                scene_quads(window)
                    .into_iter()
                    .filter(|q| q.bounds == b && !q.background.is_transparent())
                    .map(|q| q.corner_radii.top_left.0 / scale)
                    .collect::<Vec<_>>()
            });
            assert!(round.contains(&radius), "{at}: {round:?}, want {radius}");
        }
    }
}

/// A flat button that is on, where no rule of the theme fills it for
/// `CHECKED` (windows-11, material-3), has gpui-component's own selected
/// fill, `secondary_active`, also under the pointer; off, it has none.
#[gpui::test]
fn a_flat_button_that_is_on_is_filled_as_gpui_components(cx: &mut TestAppContext) {
    let on = ButtonQuery::flat().state(WidgetState::CHECKED);
    for (at, r) in themes(&[Preset::Windows11, Preset::Material3]) {
        let stated = r.button.body(on).from_state.contains(PartStated::FILL);
        assert!(!stated, "precondition: {at}");
        let mut app = cx.clone();
        let cx = window_with_preset_resolved(
            &mut app,
            &r,
            Box::new(|_, _| {
                let button = |id: &'static str, on| {
                    Button::new(id)
                        .variant(ButtonVariant::Flat)
                        .icon(gpui_component::IconName::Close)
                        .toggled(on)
                };
                div()
                    .flex()
                    .child(button("on", true))
                    .child(button("off", false))
                    .into_any_element()
            }),
        );
        redraw(cx);
        let want = cx.update(|_, cx| gpui_component::Theme::global(cx).secondary_active);
        assert!(want.a > 0.0, "precondition: {at}");
        let (on, off) = (bounds(cx, "on"), bounds(cx, "off"));
        let drawn = fills(cx, on);
        assert!(drawn.iter().any(|f| same(*f, want)), "{at}: {drawn:?}");
        let drawn = fills(cx, off);
        assert!(!drawn.iter().any(|f| same(*f, want)), "{at}: {drawn:?}");
        cx.simulate_mouse_move(centre(on), None, Modifiers::default());
        redraw(cx);
        let drawn = fills(cx, on);
        assert!(
            drawn.iter().any(|f| same(*f, want)),
            "{at}, pointed at: {drawn:?}"
        );
    }
}
