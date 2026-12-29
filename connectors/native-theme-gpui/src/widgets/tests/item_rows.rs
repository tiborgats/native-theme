//! A disabled item row, a list's, a table's, a sidebar's, a drop-down's and
//! a menu's, is dimmed once (platform-facts.md §2.1.6): by
//! `colors.disabled_opacity` under adwaita, which states a row's `DISABLED`
//! label in the resting colour, and by the colour alone under a theme that
//! states another one there. What a row holds is read as quads on both
//! cores; a label's glyphs in the GPUI Fast form alone
//! ([`scene_read::scene_glyphs`]).

use gpui::Hsla;
use native_theme::{
    IconStated, IconStyle, ListKind, ListQuery, ListVariant, ResolvedTheme, TextStyle, WidgetState,
};

use super::*;
use crate::widgets::table_parts::{CurrentCell, with_current_cell};
use crate::widgets::{
    ListRow, Menu, MenuItem, Sidebar, SidebarItem, TableParts, item_icon_opacity, item_opacity,
};

const OFF: WidgetState = WidgetState::DISABLED;

/// The colour of the marks laid in the rows, no theme's.
const MARK: u32 = 0x12ab34;

/// A square in [`MARK`], for a row's content or its icon.
fn mark() -> AnyElement {
    div()
        .size(px(10.))
        .flex_none()
        .bg(gpui::rgb(MARK))
        .into_any_element()
}

/// The alpha of each [`MARK`] painted, topmost first.
fn marks(cx: &mut VisualTestContext) -> Vec<f32> {
    let want = Hsla::from(gpui::rgb(MARK));
    let mut seen: Vec<(f32, f32)> = cx.update(|window, _| {
        scene_quads(window)
            .into_iter()
            .filter_map(|q| {
                let fill = q.background.as_solid()?;
                (Hsla { a: 1.0, ..fill } == want).then_some((q.bounds.origin.y.0, fill.a))
            })
            .collect()
    });
    seen.sort_by(|a, b| a.0.total_cmp(&b.0));
    seen.into_iter().map(|(_, alpha)| alpha).collect()
}

/// `label(DISABLED)`'s colour is the resting one.
fn same_colour(label: impl Fn(WidgetState) -> TextStyle) -> bool {
    crate::text_color_of(&label(OFF)) == crate::text_color_of(&label(WidgetState::NONE))
}

/// The one opacity `icon`, a disabled row's, is drawn at: its own where the
/// theme states it (kde-breeze's greyed icon), else its row's, `dim`.
fn icon_dim(icon: &IconStyle, dim: f32) -> f32 {
    if icon.stated.contains(IconStated::OPACITY) {
        icon.opacity
    } else {
        dim
    }
}

/// A table's label at `state`.
fn table_label(r: &ResolvedTheme, state: WidgetState) -> TextStyle {
    r.list.item_label(ListQuery::new(state).variant(ListKind {
        variant: ListVariant::Table,
        alternate: false,
    }))
}

/// A drop-down row's label at `state`: `combo_box.item_label`, else the
/// list's.
fn drop_down_label(r: &ResolvedTheme, state: WidgetState) -> TextStyle {
    let own = r.combo_box.item_label(state);
    if own.stated.is_empty() {
        r.list.item_label(ListQuery::new(state))
    } else {
        own
    }
}

/// The label style of a kind of item row at a state.
type Label = fn(&ResolvedTheme, WidgetState) -> TextStyle;

/// The label styles of each kind of item row.
const LABELS: [(&str, Label); 6] = [
    ("list", |r, s| r.list.item_label(ListQuery::new(s))),
    ("table", table_label),
    ("sidebar", |r, s| r.sidebar.item_label(s)),
    ("drop-down", drop_down_label),
    ("menu", |r, s| r.menu.item_label(s)),
    ("shortcut", |r, s| r.menu.shortcut(s)),
];

/// The two themes the rows are drawn under, each with what dims a disabled
/// row: adwaita by `colors.disabled_opacity`, and kde-breeze, whose
/// disabled rows have their own colour, by that alone, also where it is
/// given adwaita's opacity.
fn themes() -> Vec<(ResolvedTheme, f32)> {
    let mut themes = Vec::new();
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        let adwaita = preset_resolved(Preset::Adwaita, &ctx);
        let opacity = adwaita.colors.disabled_opacity;
        assert_eq!(opacity, 0.5, "precondition");
        for (row, label) in LABELS {
            let same = same_colour(|s| label(&adwaita, s));
            assert!(same, "precondition: adwaita's {row}");
        }
        let mut kde = preset_resolved(Preset::KdeBreeze, &ctx);
        kde.colors.disabled_opacity = opacity;
        for (row, label) in LABELS {
            let same = same_colour(|s| label(&kde, s));
            assert!(!same, "precondition: kde-breeze's {row}");
        }
        themes.push((adwaita, opacity));
        themes.push((kde, 1.0));
    }
    themes
}

/// [`themes`], each stating a sidebar's item at rest, which adwaita does not:
/// where a theme states none, the sidebar is gpui-component's own, whose
/// disabled label is its `muted_foreground`.
fn sidebar_themes() -> Vec<(ResolvedTheme, f32)> {
    use native_theme::{PartPatch, SidebarRule, Stroke, ThemePatch};
    let mut themes = themes();
    for (r, _) in &mut themes {
        if r.sidebar.item(WidgetState::NONE).stated.is_empty() {
            let item = PartPatch::new().stroke(Stroke::None);
            r.apply_patch(&ThemePatch::new().sidebar(SidebarRule::new().item(item)));
        }
    }
    themes
}

/// Under every preset, each kind of row is dimmed by its colour or by the
/// opacity, never by both, and by no opacity while enabled.
#[test]
fn a_rows_label_is_dimmed_by_its_colour_or_by_the_opacity() {
    for &preset in Preset::ALL {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let r = preset_resolved(preset, &ctx);
            let opacity = r.colors.disabled_opacity;
            for (row, label) in LABELS {
                let label = |s| label(&r, s);
                let what = format!("{preset:?} {:?}, {row}", ctx.scheme);
                let want = (same_colour(label) && opacity < 1.0).then_some(opacity);
                assert_eq!(item_opacity(&r, OFF, label), want, "{what}");
                assert_eq!(item_opacity(&r, WidgetState::NONE, label), None, "{what}");
                // One answer for every row, a selected one too.
                for state in [WidgetState::SELECTED, WidgetState::HOVER] {
                    assert_eq!(item_opacity(&r, state, label), None, "{what}");
                    assert_eq!(item_opacity(&r, state | OFF, label), want, "{what}");
                }
            }
        }
    }
}

/// An icon whose own `DISABLED` rendering the theme states keeps to it; one
/// it states none for dims with its row.
#[test]
fn an_icon_with_its_own_dimming_takes_no_opacity_of_its_row() {
    let kde = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let icon = |s| kde.list.item_icon(ListQuery::new(s));
    assert_eq!(item_icon_opacity(Some(0.5), icon), None);
    let plain = |_| native_theme::IconStyle::default();
    assert_eq!(item_icon_opacity(Some(0.5), plain), Some(0.5));
    assert_eq!(item_icon_opacity(None, plain), None);
}

/// A list's rows: the content and the icon of an enabled row, of a disabled
/// one and of a disabled view's, unselected and selected.
#[gpui::test]
fn a_disabled_list_row_is_dimmed_once(cx: &mut TestAppContext) {
    use gpui_component::Selectable as _;
    for (r, dim) in themes() {
        let mut app = cx.clone();
        let cx = window_with_preset_resolved(
            &mut app,
            &r,
            Box::new(|_, _| {
                let row = |id: &'static str| ListRow::new(id).icon(mark()).child(mark());
                div()
                    .w(px(200.))
                    .child(row("on"))
                    .child(row("off").disabled(true))
                    .child(row("view").view_disabled(true))
                    .child(row("chosen").selected(true).view_disabled(true))
                    .into_any_element()
            }),
        );
        redraw(cx);
        let icon = |state| icon_dim(&r.list.item_icon(ListQuery::new(state)), dim);
        let (off, chosen) = (icon(OFF), icon(OFF | WidgetState::SELECTED));
        assert_eq!(marks(cx), [1.0, 1.0, off, dim, off, dim, chosen, dim]);
    }
}

/// A table's cells: an enabled row's, a disabled row's of an enabled view,
/// and a disabled view's, unselected and selected.
#[gpui::test]
fn a_disabled_tables_cell_is_dimmed_once(cx: &mut TestAppContext) {
    for (r, dim) in themes() {
        let mut app = cx.clone();
        let cx = window_with_preset_resolved(
            &mut app,
            &r,
            Box::new(|_, cx| {
                let on = TableParts::of(cx, gpui_component::Size::Medium);
                let view = on.clone().disabled(true);
                let row = CurrentCell {
                    disabled: true,
                    ..Default::default()
                };
                div()
                    .w(px(200.))
                    .children(
                        [
                            on.cell(mark(), false),
                            with_current_cell(row, || on.cell(mark(), false)),
                            view.cell(mark(), false),
                            view.cell(mark(), true),
                        ]
                        .map(|cell| div().h(px(30.)).child(cell)),
                    )
                    .into_any_element()
            }),
        );
        redraw(cx);
        assert_eq!(marks(cx), [1.0, dim, dim, dim]);
    }
}

/// A sidebar's icon, of an enabled sidebar and of a disabled one.
#[gpui::test]
fn a_disabled_sidebars_icon_is_dimmed_once(cx: &mut TestAppContext) {
    for (r, dim) in sidebar_themes() {
        let icon = icon_dim(&r.sidebar.item_icon(OFF), dim);
        for (disabled, want) in [(false, 1.0), (true, icon)] {
            let mut app = cx.clone();
            let cx = window_with_preset_resolved(
                &mut app,
                &r,
                Box::new(move |_, _| {
                    let side = Sidebar::new("side")
                        .disabled(disabled)
                        .item(SidebarItem::new("One").icon(mark()));
                    div().w(px(200.)).h(px(200.)).child(side).into_any_element()
                }),
            );
            redraw(cx);
            assert_eq!(marks(cx), [want], "disabled: {disabled}");
        }
    }
}

/// A window of a menu of three rows, "On", "Off" disabled and "Bad",
/// disabled and marked destructive, each with a shortcut's room and an icon.
fn menu_window<'a>(app: &'a mut TestAppContext, r: &ResolvedTheme) -> &'a mut VisualTestContext {
    let cx = window_with_preset_resolved(
        app,
        r,
        Box::new(|window, cx| {
            let menu = window.use_keyed_state("menu", cx, |_, cx| {
                Menu::inline(cx, |b| {
                    let item = |label| MenuItem::new(label).icon_drawn(|_| mark());
                    b.item(item("On"))
                        .item(item("Off").disabled(true))
                        .item(item("Bad").disabled(true).danger(true))
                })
            });
            let menu = menu.read(cx).clone();
            div().w(px(240.)).child(menu).into_any_element()
        }),
    );
    redraw(cx);
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(400));
    cx.update(|window, cx| window.simulate_next_frame(cx));
    redraw(cx);
    cx
}

/// A menu's icons, of an enabled row and of two disabled ones.
#[gpui::test]
fn a_disabled_menu_rows_icon_is_dimmed_once(cx: &mut TestAppContext) {
    for (r, dim) in themes() {
        let mut app = cx.clone();
        let cx = menu_window(&mut app, &r);
        assert_eq!(marks(cx), [1.0, dim, dim]);
    }
}

/// Under ios-13, which letters a disabled row in its own colour and states a
/// `colors.disabled_opacity` too, an icon in colours of its own is dimmed by
/// that opacity, once, as the label's colour does not reach it: a list's
/// and a menu's, and a colour's box; what else the row holds is not. So is
/// a sidebar's, whose label ios-13 states no disabled colour for.
#[gpui::test]
fn a_picture_is_dimmed_where_the_labels_colour_is(cx: &mut TestAppContext) {
    use crate::widgets::{ColorChoice, ColorField, DropDownState};
    use native_theme::{PartPatch, SidebarRule, Stroke, ThemePatch};
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        let mut r = preset_resolved(Preset::Ios13, &ctx);
        let item = PartPatch::new().stroke(Stroke::None);
        r.apply_patch(&ThemePatch::new().sidebar(SidebarRule::new().item(item)));
        let dim = r.colors.disabled_opacity;
        assert!(dim < 1.0, "precondition");
        // A sidebar's label is dimmed by the opacity, with its icon.
        let drawn = ["list", "drop-down", "menu", "sidebar"];
        for (row, label) in LABELS.into_iter().filter(|(row, _)| drawn.contains(row)) {
            let same = same_colour(|s| label(&r, s));
            assert_eq!(same, row == "sidebar", "precondition: {row}");
        }
        let mut app = cx.clone();
        let cx = window_with_preset_resolved(
            &mut app,
            &r,
            Box::new(|window, cx| {
                let row = |id: &'static str| ListRow::new(id).icon(mark()).child(mark());
                let side = Sidebar::new("side")
                    .disabled(true)
                    .item(SidebarItem::new("One").icon(mark()));
                let menu = window.use_keyed_state("menu", cx, |_, cx| {
                    Menu::inline(cx, |b| {
                        let icon = |paint: &crate::widgets::RowIconPaint| {
                            crate::widgets::at_opacity(div(), paint.opacity)
                                .child(mark())
                                .into_any_element()
                        };
                        b.item(MenuItem::new("On").icon_drawn(icon))
                            .item(MenuItem::new("Off").disabled(true).icon_drawn(icon))
                    })
                });
                let menu = menu.read(cx).clone();
                let colours = window.use_keyed_state("cf-state", cx, |window, cx| {
                    let choice = |name, off| ColorChoice::new(name, gpui::red()).disabled(off);
                    let choices = vec![choice("On", false), choice("Off", true)];
                    DropDownState::colors(choices, Some(gpui::red()), window, cx)
                });
                div()
                    .w(px(200.))
                    .child(row("on"))
                    .child(row("off").disabled(true))
                    .child(div().h(px(60.)).child(side))
                    .child(div().h(px(120.)).child(menu))
                    .child(ColorField::new(&colours).id("cf").w(px(150.)))
                    .into_any_element()
            }),
        );
        super::button::settle(cx);
        assert_eq!(marks(cx), [1.0, 1.0, dim, 1.0, dim, 1.0, dim]);
        let field = bounds(cx, "cf");
        cx.simulate_click(centre(field), gpui::Modifiers::default());
        super::button::settle(cx);
        let red = gpui::red();
        let mut boxes: Vec<(f32, f32)> = cx.update(|window, _| {
            scene_quads(window)
                .into_iter()
                .filter_map(|q| {
                    let fill = q.background.as_solid()?;
                    (Hsla { a: 1.0, ..fill } == red).then_some((q.bounds.origin.y.0, fill.a))
                })
                .collect()
        });
        boxes.sort_by(|a, b| a.0.total_cmp(&b.0));
        let alphas: Vec<f32> = boxes.into_iter().map(|(_, alpha)| alpha).collect();
        assert_eq!(alphas.last(), Some(&dim), "{alphas:?}");
        assert_eq!(alphas.iter().filter(|a| **a == dim).count(), 1);
    }
}

#[cfg(feature = "gpui-fast")]
mod letters {
    //! The labels' glyphs ([`scene_read::PaintedGlyphs`]).

    use gpui_component::IndexPath;
    use gpui_component::searchable_list::{SearchableListItem, SearchableVec};

    use super::*;

    /// `themes`, each with lines tall enough for the test font: it draws a
    /// glyph on a baseline 0.65 em below the middle of its line, past the
    /// end of adwaita's (1.21 em), where a label that cuts its text paints
    /// none.
    fn tall_lines(mut themes: Vec<(ResolvedTheme, f32)>) -> Vec<(ResolvedTheme, f32)> {
        for (r, _) in &mut themes {
            r.typography.line_height_multiplier = 1.5;
        }
        themes
    }

    /// A test app whose glyphs are painted.
    fn lettered(base: &TestAppContext) -> TestAppContext {
        TestAppContext::build_with_text_system(
            base.dispatcher.clone(),
            None,
            std::sync::Arc::new(scene_read::PaintedGlyphs),
        )
    }

    /// Asserts that each glyph painted within `selector`'s box, one at
    /// least, has `text`'s colour at `dim` of its alpha.
    fn assert_lettered(
        cx: &mut VisualTestContext,
        selector: &'static str,
        text: &TextStyle,
        dim: f32,
        what: &str,
    ) {
        let place = bounds(cx, selector);
        let drawn: Vec<gpui::Rgba> = cx.update(|window, _| {
            let place = place.scale(window.scale_factor());
            // The test font's baseline may lie a little below the line.
            let place = Bounds::new(
                place.origin,
                gpui::size(place.size.width, place.size.height * 1.25),
            );
            scene_read::scene_glyphs(window)
                .into_iter()
                .filter(|(glyph, _)| place.contains(&glyph.center()))
                .map(|(_, colour)| colour.to_rgb())
                .collect()
        });
        let Some(colour) = crate::text_color_of(text) else {
            panic!("{what}: the theme states no colour");
        };
        let want = colour.opacity(dim).to_rgb();
        let same = |c: &gpui::Rgba| {
            [(c.r, want.r), (c.g, want.g), (c.b, want.b), (c.a, want.a)]
                .iter()
                .all(|(a, b)| (a - b).abs() <= 1.0 / 255.0)
        };
        assert!(
            !drawn.is_empty() && drawn.iter().all(same),
            "{what}: {drawn:?}, want {want:?}"
        );
    }

    #[gpui::test]
    fn a_disabled_sidebars_label_is_dimmed_once(cx: &mut TestAppContext) {
        for (r, dim) in tall_lines(sidebar_themes()) {
            for (disabled, state, dim) in [(false, WidgetState::NONE, 1.0), (true, OFF, dim)] {
                let mut app = lettered(cx);
                let cx = window_with_preset_resolved(
                    &mut app,
                    &r,
                    Box::new(move |_, _| {
                        let side = Sidebar::new("side")
                            .disabled(disabled)
                            .item(SidebarItem::new("One"));
                        div().w(px(200.)).h(px(200.)).child(side).into_any_element()
                    }),
                );
                redraw(cx);
                let text = r.sidebar.item_label(state);
                let what = format!("disabled: {disabled}");
                assert_lettered(cx, "native-sidebar-text-0", &text, dim, &what);
            }
        }
    }

    #[gpui::test]
    fn a_disabled_menu_rows_label_is_dimmed_once(cx: &mut TestAppContext) {
        for (r, dim) in themes() {
            let mut app = lettered(cx);
            let cx = menu_window(&mut app, &r);
            for (row, state, dim) in [
                ("native-menu-label-0-0", WidgetState::NONE, 1.0),
                ("native-menu-label-0-1", OFF, dim),
                ("native-menu-label-0-2", OFF, dim),
            ] {
                assert_lettered(cx, row, &r.menu.item_label(state), dim, row);
            }
        }
    }

    /// A drop-down's item, disabled where its title is "Off".
    #[derive(Clone)]
    struct Item(gpui::SharedString);

    impl SearchableListItem for Item {
        type Value = gpui::SharedString;

        fn title(&self) -> gpui::SharedString {
            self.0.clone()
        }

        fn render(&self, _: &mut Window, _: &mut App) -> impl IntoElement {
            let name = self.0.clone();
            div()
                .debug_selector(move || format!("dd-row-{name}"))
                .child(self.0.clone())
        }

        fn value(&self) -> &gpui::SharedString {
            &self.0
        }

        fn disabled(&self) -> bool {
            self.0 == "Off"
        }
    }

    #[gpui::test]
    fn a_disabled_drop_downs_row_is_dimmed_once(cx: &mut TestAppContext) {
        for (r, dim) in tall_lines(themes()) {
            let mut app = lettered(cx);
            let cx = window_with_preset_resolved(
                &mut app,
                &r,
                Box::new(|window, cx| {
                    let state = window.use_keyed_state("dd-state", cx, |window, cx| {
                        let items = ["One", "On", "Off"].map(|t| Item(t.into())).to_vec();
                        let chosen = vec![IndexPath::default()];
                        DropDownState::new(SearchableVec::new(items), chosen, window, cx)
                    });
                    div()
                        .w(px(150.))
                        .child(DropDown::new(&state).id("dd"))
                        .into_any_element()
                }),
            );
            redraw(cx);
            let field = bounds(cx, "dd");
            cx.simulate_click(centre(field), gpui::Modifiers::default());
            for _ in 0..2 {
                cx.run_until_parked();
                cx.executor()
                    .advance_clock(std::time::Duration::from_millis(1000));
                cx.update(|window, cx| window.simulate_next_frame(cx));
                redraw(cx);
            }
            for (row, state, dim) in [
                ("dd-row-On", WidgetState::NONE, 1.0),
                ("dd-row-Off", OFF, dim),
            ] {
                assert_lettered(cx, row, &drop_down_label(&r, state), dim, row);
            }
        }
    }
}
