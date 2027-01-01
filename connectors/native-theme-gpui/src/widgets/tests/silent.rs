//! What a widget draws of a part whose property the theme leaves unstated:
//! what the connector drew there before it had the widget, a constant of its
//! showcase or gpui-component's own look, never nothing. [`SILENT`] lists
//! every such property of the parts the widgets lay out; the tests after it
//! read each one drawn. Expected values are literals, or gpui-component's
//! token by its name. Shadows and letters are read in the GPUI Fast form
//! alone ([`scene_read::scene_shadows`], [`scene_read::scene_glyphs`]).

use std::collections::BTreeSet;

use gpui::{Half as _, Hsla, ScrollHandle, SharedString, size};
use gpui_component::input::{Editor, EditorState, InputState};
use gpui_component::searchable_list::SearchableVec;
use gpui_component::{ActiveTheme as _, Colorize as _, IndexPath, StyleSized as _};
use native_theme::{ButtonQuery, ButtonVariant, PartStated, PartStyle, ResolvedTheme, Stroke};

use super::overlay::settle;
use super::*;
use crate::widgets::{
    Button, CodeEditor, DateField, DateFieldState, DropDown, DropDownState, Menu, MenuItem,
    Sidebar, SidebarItem, TableParts, TextField, scroll_area,
};

const NONE: WidgetState = WidgetState::NONE;
const HOVER: WidgetState = WidgetState::HOVER;
const PRESSED: WidgetState = WidgetState::PRESSED;
const SELECTED: WidgetState = WidgetState::SELECTED;

/// Every preset but kde-breeze, whose parts are measured whole.
const OTHERS: &[Preset] = &[
    Preset::Adwaita,
    Preset::MacosMonterey,
    Preset::MacosTahoe,
    Preset::MacosGoldenGate,
    Preset::Windows11,
    Preset::Material3,
    Preset::Ios13,
];

/// The presets whose parts are measured least.
const BARE: &[Preset] = &[Preset::Material3, Preset::Ios13];

/// [`BARE`]'s and the macOS ones.
const MACOS_AND_BARE: &[Preset] = &[
    Preset::MacosMonterey,
    Preset::MacosTahoe,
    Preset::MacosGoldenGate,
    Preset::Material3,
    Preset::Ios13,
];

// ---------------------------------------------------------------------------
// The matrix: which properties are unstated, and where
// ---------------------------------------------------------------------------

type PartOf = fn(&ResolvedTheme) -> PartStyle;

/// The parts the widgets draw, each with the properties its widget reads of
/// it.
const HOMES: &[(&str, PartOf, &[&str])] = &[
    (
        "popover.panel",
        |r| r.popover.panel.clone(),
        &["fill", "line", "corners", "shadow"],
    ),
    (
        "menu.panel",
        |r| r.menu.panel(NONE),
        &["fill", "line", "corners", "shadow", "padding"],
    ),
    (
        "menu.separator",
        |r| r.menu.separator(NONE),
        &["fill", "thickness", "margin"],
    ),
    (
        "tooltip.panel",
        |r| r.tooltip.panel.clone(),
        &["fill", "line", "corners", "shadow"],
    ),
    (
        "dialog.panel",
        |r| r.dialog.panel.clone(),
        &["fill", "line", "corners", "shadow"],
    ),
    (
        "card.container",
        |r| r.card.container(NONE),
        &["fill", "line", "corners", "shadow"],
    ),
    (
        "calendar.popup",
        |r| r.calendar.popup.clone(),
        &["fill", "shadow"],
    ),
    (
        "combo_box.list",
        |r| r.combo_box.list(NONE),
        &["fill", "shadow"],
    ),
    (
        "list.highlight, hovered",
        |r| r.list.highlight(HOVER),
        &["fill", "corners"],
    ),
    (
        "list.highlight, selected",
        |r| r.list.highlight(SELECTED),
        &["fill", "corners"],
    ),
    ("list.header", |r| r.list.header(NONE), &["fill"]),
    (
        "list.header_separator",
        |r| r.list.header_separator(NONE),
        &["fill"],
    ),
    ("menu.item", |r| r.menu.item(NONE), &["height"]),
    (
        "menu.item, hovered",
        |r| r.menu.item(HOVER),
        &["fill", "corners"],
    ),
    (
        "sidebar.item, hovered",
        |r| r.sidebar.item(HOVER),
        &["fill", "corners"],
    ),
    (
        "sidebar.item, selected",
        |r| r.sidebar.item(SELECTED),
        &["fill", "corners"],
    ),
    (
        "scrollbar.thumb, at rest",
        |r| r.scrollbar.thumb(NONE),
        &["fill", "corners"],
    ),
    (
        "scrollbar.thumb, hovered",
        |r| r.scrollbar.thumb(HOVER),
        &["fill", "corners"],
    ),
];

/// The unstated properties of [`HOMES`], each with the presets that leave it
/// so, light and dark, and what is drawn there.
const SILENT: &[(&str, &str, &[Preset], &str)] = &[
    // gpui-component's popover's, `styled.rs`, `popover_shadow`.
    (
        "popover.panel",
        "shadow",
        BARE,
        "SURFACES, as the menu, the drop-down, the calendar and the toast",
    ),
    (
        "menu.panel",
        "line",
        &[Preset::MacosMonterey, Preset::Material3, Preset::Ios13],
        "popover.panel's",
    ),
    ("menu.panel", "corners", &[Preset::Ios13], "popover.panel's"),
    ("menu.panel", "shadow", BARE, "SURFACES"),
    (
        "menu.panel",
        "padding",
        BARE,
        "popover.panel's, else 0.25 rem",
    ),
    (
        "menu.separator",
        "thickness",
        BARE,
        "separator.thickness, a device pixel at least",
    ),
    (
        "menu.separator",
        "margin",
        BARE,
        "none, the rows' gap alone",
    ),
    ("tooltip.panel", "shadow", &[Preset::Ios13], "SURFACES"),
    ("dialog.panel", "shadow", BARE, "SURFACES"),
    ("card.container", "shadow", BARE, "SURFACES, as the sheet"),
    (
        "calendar.popup",
        "fill",
        MACOS_AND_BARE,
        "menu.panel's, padded 0.75 rem",
    ),
    ("calendar.popup", "shadow", MACOS_AND_BARE, "menu.panel's"),
    ("combo_box.list", "fill", BARE, "popover.panel's"),
    ("combo_box.list", "shadow", BARE, "SURFACES"),
    (
        "list.highlight, hovered",
        "corners",
        BARE,
        "a day's: layout.corner_radius; a drop-down's row's: 4 px less",
    ),
    (
        "list.highlight, selected",
        "corners",
        BARE,
        "as the hovered one's",
    ),
    (
        "list.header_separator",
        "fill",
        &[Preset::Windows11, Preset::Material3, Preset::Ios13],
        "list.grid_color, none where list.grid_shown is false",
    ),
    (
        "menu.item",
        "height",
        &[Preset::Ios13],
        "1.625 rem, gpui-component's row",
    ),
    (
        "menu.item, hovered",
        "corners",
        BARE,
        "layout.corner_radius less 0.25 rem",
    ),
    (
        "sidebar.item, hovered",
        "corners",
        BARE,
        "layout.corner_radius",
    ),
    (
        "sidebar.item, selected",
        "corners",
        BARE,
        "as the hovered one's",
    ),
    (
        "scrollbar.thumb, at rest",
        "corners",
        BARE,
        "layout.corner_radius",
    ),
    (
        "scrollbar.thumb, hovered",
        "corners",
        BARE,
        "as the resting one's",
    ),
];

/// The properties left unstated in the dark alone: no fact gives the line
/// just inside the edge of macOS 12's dark panels; none is drawn, and the
/// shadow's first layer lines the panel outside.
const SILENT_IN_THE_DARK: &[(&str, &str, Preset)] = &[
    ("popover.panel", "line", Preset::MacosMonterey),
    ("dialog.panel", "line", Preset::MacosMonterey),
];

/// Whether `part` leaves `property` unstated.
fn unstated(part: &PartStyle, property: &str) -> bool {
    let sides = |sides: [PartStated; 4]| !sides.iter().any(|side| part.stated.contains(*side));
    match property {
        "fill" => !part.stated.contains(PartStated::FILL),
        "line" => !part.stated.contains(PartStated::STROKE),
        "corners" => !part.stated.contains(PartStated::CORNERS),
        "shadow" => !part.stated.contains(PartStated::SHADOWS),
        "padding" => sides([
            PartStated::PADDING_TOP,
            PartStated::PADDING_RIGHT,
            PartStated::PADDING_BOTTOM,
            PartStated::PADDING_LEFT,
        ]),
        "margin" => sides([
            PartStated::MARGIN_TOP,
            PartStated::MARGIN_RIGHT,
            PartStated::MARGIN_BOTTOM,
            PartStated::MARGIN_LEFT,
        ]),
        "thickness" => {
            let [_, thickness] = part.min_size;
            thickness.is_none()
        }
        // Neither a size nor the padding that makes one round the text.
        "height" => {
            let ([_, least], [_, most]) = (part.min_size, part.max_size);
            let padded = [PartStated::PADDING_TOP, PartStated::PADDING_BOTTOM]
                .iter()
                .any(|side| part.stated.contains(*side));
            least.is_none() && most.is_none() && !padded
        }
        _ => false,
    }
}

/// `presets`' themes, light and dark, by name.
fn themes(presets: &[Preset]) -> Vec<(String, Preset, ResolvedTheme)> {
    let mut themes = Vec::new();
    for &preset in presets {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let name = format!("{preset:?} {:?}", ctx.scheme);
            themes.push((name, preset, preset_resolved(preset, &ctx)));
        }
    }
    themes
}

/// The properties the bundled presets leave unstated are [`SILENT`]'s and
/// [`SILENT_IN_THE_DARK`]'s, no more and no fewer.
#[test]
fn every_unstated_property_is_listed() {
    let mut found = BTreeSet::new();
    let mut listed = BTreeSet::new();
    for (name, preset, theme) in themes(Preset::ALL) {
        for (home, part, properties) in HOMES {
            let part = part(&theme);
            for property in *properties {
                if unstated(&part, property) {
                    found.insert(format!("{home}, {property}: {name}"));
                }
            }
        }
        for (home, property, presets, _) in SILENT {
            if presets.contains(&preset) {
                listed.insert(format!("{home}, {property}: {name}"));
            }
        }
        for (home, property, silent) in SILENT_IN_THE_DARK {
            if *silent == preset && theme.is_dark() {
                listed.insert(format!("{home}, {property}: {name}"));
            }
        }
    }
    let unlisted: Vec<_> = found.difference(&listed).collect();
    let stated: Vec<_> = listed.difference(&found).collect();
    assert!(
        unlisted.is_empty() && stated.is_empty(),
        "not listed: {unlisted:#?}\nlisted but stated: {stated:#?}"
    );
}

/// The presets with no rule for the fill of a button under the pointer nor
/// pressed, which is then gpui-component's
/// ([`a_button_without_a_pointers_rule_answers_as_components`]): every other
/// button's fill has a rule for both.
#[test]
fn the_presets_without_a_pointers_rule_are_listed() {
    let homes: [(&str, StateOf, &[Preset]); 4] = [
        ("Standard", |r, s| r.button.body(s), &[]),
        (
            "Flat",
            |r, s| r.button.body(ButtonQuery::flat().state(s)),
            &[],
        ),
        (
            "Primary",
            |r, s| r.button.body(ButtonQuery::primary().state(s)),
            BARE,
        ),
        ("a toolbar's", |r, s| r.toolbar.button(s), BARE),
    ];
    let mut faults = Vec::new();
    for (name, preset, theme) in themes(Preset::ALL) {
        for (home, part, silent) in homes {
            for state in [HOVER, PRESSED] {
                let ruled = part(&theme, state).from_state.contains(PartStated::FILL);
                if ruled == silent.contains(&preset) {
                    faults.push(format!("{name}, {home} at {state:?}: a rule: {ruled}"));
                }
            }
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// A part at a state.
type StateOf = fn(&ResolvedTheme, WidgetState) -> PartStyle;

/// The presets that state a destructive button (gnome.md E11; macOS 12's its
/// label alone, macos-rows.md MAC-27.1).
const DESTRUCTIVE: &[Preset] = &[
    Preset::Adwaita,
    Preset::MacosMonterey,
    Preset::MacosTahoe,
    Preset::MacosGoldenGate,
];

/// Whether `theme` has a rule of its own for `variant`, at rest, under the
/// pointer or pressed.
fn has_a_rule(theme: &ResolvedTheme, variant: ButtonVariant) -> bool {
    [NONE, HOVER, PRESSED].into_iter().any(|state| {
        let [own, standard] = [variant, ButtonVariant::Standard]
            .map(|variant| ButtonQuery::from(variant).state(state));
        theme.button.body(own).fill != theme.button.body(standard).fill
            || theme.button.label(own).color != theme.button.label(standard).color
    })
}

/// No preset but [`DESTRUCTIVE`]'s, of that one, has a rule of its own for
/// these variants of a button, which are then gpui-component's
/// ([`a_variant_without_a_rule_is_components`]).
#[test]
fn the_presets_that_state_these_button_variants_are_listed() {
    let mut faults = Vec::new();
    for (name, preset, theme) in themes(Preset::ALL) {
        for variant in [
            ButtonVariant::Secondary,
            ButtonVariant::Destructive,
            ButtonVariant::Outlined,
            ButtonVariant::Glass,
            ButtonVariant::Link,
        ] {
            let listed = variant == ButtonVariant::Destructive && DESTRUCTIVE.contains(&preset);
            let ruled = has_a_rule(&theme, variant);
            if ruled != listed {
                faults.push(format!("{name}: {variant:?}, a rule: {ruled}"));
            }
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

// ---------------------------------------------------------------------------
// The windows
// ---------------------------------------------------------------------------

/// A 1000 by 800 window under `theme` drawing `build` in gpui-component's
/// `Root`, as an application's, whose rem is the theme's font size.
fn window(cx: &mut TestAppContext, theme: &ResolvedTheme, build: Build) -> VisualTestContext {
    let applied = cx.update(|cx| {
        gpui_component::init(cx);
        cx.set_reduce_motion(true);
        crate::apply(theme, cx)
    });
    assert_eq!(applied, Ok(()), "the theme maps");
    page(cx, build)
}

/// A 1000 by 800 window drawing `build` in gpui-component's `Root`, under
/// what is installed.
fn page(cx: &mut TestAppContext, build: Build) -> VisualTestContext {
    let handle = cx.add_window(|window, cx| {
        let page = cx.new(|_| Harness { build });
        gpui_component::Root::new(page, window, cx)
    });
    let mut cx = VisualTestContext::from_window(handle.into(), cx);
    cx.simulate_resize(size(px(1000.), px(800.)));
    draw(&mut cx);
    cx
}

/// The window drawn anew until what one frame asks of the next is drawn.
fn draw(cx: &mut VisualTestContext) {
    for _ in 0..3 {
        cx.run_until_parked();
        repaint(cx);
    }
}

/// Presses the control named `selector`.
fn click(cx: &mut VisualTestContext, selector: &'static str) {
    if let Some(at) = cx.debug_bounds(selector) {
        cx.simulate_click(at.center(), Modifiers::default());
    }
    settle(cx);
    draw(cx);
}

/// A menu of two rows, a separator and a row.
fn menu(cx: &mut TestAppContext, theme: &ResolvedTheme) -> VisualTestContext {
    menu_in(|build| window(cx, theme, build))
}

/// [`menu`]'s in the window `open` makes.
fn menu_in(open: impl FnOnce(Build) -> VisualTestContext) -> VisualTestContext {
    let slot: Rc<RefCell<Option<Entity<Menu>>>> = Rc::default();
    let held = slot.clone();
    let mut cx = open(Box::new(move |_, _| {
        div()
            .size_full()
            .p(px(40.))
            .flex()
            .items_start()
            .children(held.borrow().clone())
            .into_any_element()
    }));
    let menu = cx.update(|window, cx| {
        Menu::build(window, cx, |b| {
            b.item(MenuItem::new("Open"))
                .item(MenuItem::new("Save"))
                .separator()
                .item(MenuItem::new("Quit"))
        })
    });
    *slot.borrow_mut() = Some(menu);
    draw(&mut cx);
    settle(&mut cx);
    draw(&mut cx);
    cx
}

/// An open drop-down of two rows, the first chosen.
fn drop_down(cx: &mut TestAppContext, theme: &ResolvedTheme) -> VisualTestContext {
    let mut cx = window(
        cx,
        theme,
        Box::new(|window, cx| {
            let state = window.use_keyed_state("choices", cx, |window, cx| {
                let items = ["One", "Two"].map(SharedString::from).to_vec();
                let chosen = vec![IndexPath::default()];
                DropDownState::new(SearchableVec::new(items), chosen, window, cx)
            });
            div()
                .p(px(40.))
                .child(DropDown::new(&state).id("dd"))
                .into_any_element()
        }),
    );
    click(&mut cx, "dd");
    cx
}

/// The calendar of a date field at 16 December 2020.
fn calendar(cx: &mut TestAppContext, theme: &ResolvedTheme) -> VisualTestContext {
    let mut cx = window(
        cx,
        theme,
        Box::new(|window, cx| {
            let state = window.use_keyed_state("date", cx, |window, cx| {
                DateFieldState::new(window, cx).with_date(jiff::civil::date(2020, 12, 16))
            });
            div()
                .p(px(40.))
                .child(DateField::new(&state).id("date"))
                .into_any_element()
        }),
    );
    click(&mut cx, "date");
    cx
}

// ---------------------------------------------------------------------------
// What is read of a frame
// ---------------------------------------------------------------------------

/// `a` and `b` are one colour to a step of 8 bits.
fn same(a: Hsla, b: Hsla) -> bool {
    let (a, b) = (a.to_rgb(), b.to_rgb());
    [(a.r, b.r), (a.g, b.g), (a.b, b.b), (a.a, b.a)]
        .iter()
        .all(|(a, b)| (a - b).abs() <= 1.0 / 255.0)
}

fn hex(colour: Hsla) -> String {
    let c = colour.to_rgb();
    let [r, g, b] = [c.r, c.g, c.b].map(|v| (v * 255.0).round() as u8);
    format!("#{r:02x}{g:02x}{b:02x} at {:.3}", c.a)
}

/// `a` is `b` to a device pixel of the test window, half a logical one.
fn near(a: f32, b: f32) -> bool {
    (a - b).abs() <= 0.51
}

/// A quad painted, in logical pixels.
#[derive(Clone, Copy, Debug)]
struct Painted {
    bounds: Bounds<Pixels>,
    fill: Option<Hsla>,
    line: Option<Hsla>,
    /// Its line's widths, top, right, bottom, left.
    widths: [f32; 4],
    /// The top left corner's radius.
    radius: f32,
}

fn quads(cx: &mut VisualTestContext) -> Vec<Painted> {
    cx.update(|window, _| {
        let scale = window.scale_factor();
        let logical = |v: gpui::ScaledPixels| px(v.0 / scale);
        part_quads(window)
            .into_iter()
            .map(|quad| {
                let w = &quad.border_widths;
                let widths = [w.top, w.right, w.bottom, w.left].map(|w| w.0 / scale);
                let lined = widths.iter().any(|w| *w > 0.0);
                Painted {
                    bounds: Bounds {
                        origin: point(logical(quad.bounds.origin.x), logical(quad.bounds.origin.y)),
                        size: size(
                            logical(quad.bounds.size.width),
                            logical(quad.bounds.size.height),
                        ),
                    },
                    fill: quad.background.as_solid().filter(|c| c.a > 0.0),
                    line: Some(quad.border_color).filter(|c| lined && c.a > 0.0),
                    widths,
                    radius: quad.corner_radii.top_left.0 / scale,
                }
            })
            .collect()
    })
}

/// The quads painted and the connector's parts painted as paths, as one
/// with continuous corners is (macOS 26's and 27's), a line's box its outer
/// edge; the radius of a path's corners is not read, and is 0 here.
fn painted(cx: &mut VisualTestContext) -> Vec<Painted> {
    crate::widgets::frame::take_paths();
    repaint(cx);
    let mut painted = quads(cx);
    let scale = cx.update(|window, _| window.scale_factor());
    let paths = crate::widgets::frame::take_paths().into_iter();
    painted.extend(paths.map(|(b, width, colour)| {
        let logical = |v: gpui::ScaledPixels| px(v.0 / scale);
        let line = width.unwrap_or(0.0) / scale;
        Painted {
            bounds: Bounds {
                origin: point(logical(b.origin.x), logical(b.origin.y)),
                size: size(logical(b.size.width), logical(b.size.height)),
            }
            .dilate(px(line / 2.0)),
            fill: Some(colour).filter(|c| width.is_none() && c.a > 0.0),
            line: Some(colour).filter(|c| line > 0.0 && c.a > 0.0),
            widths: [line; 4],
            radius: 0.0,
        }
    }));
    painted
}

/// The smallest filled part round the element named `inner`: the panel it
/// lies in.
fn panel_round(cx: &mut VisualTestContext, inner: &'static str) -> Option<Bounds<Pixels>> {
    let inner = cx.debug_bounds(inner)?;
    let slack = px(0.51);
    painted(cx)
        .into_iter()
        .filter(|quad| {
            let b = quad.bounds;
            quad.fill.is_some()
                && b.left() <= inner.left() + slack
                && b.top() <= inner.top() + slack
                && b.right() >= inner.right() - slack
                && b.bottom() >= inner.bottom() - slack
        })
        .map(|quad| quad.bounds)
        .min_by(|a, b| {
            let area = |b: &Bounds<Pixels>| f32::from(b.size.width) * f32::from(b.size.height);
            area(a).total_cmp(&area(b))
        })
}

// ---------------------------------------------------------------------------
// Shadows
// ---------------------------------------------------------------------------

#[cfg(feature = "gpui-fast")]
mod shadows {
    use super::*;
    use crate::widgets::{
        DialogButton, Shown, Toast, Tooltip, open_dialog, open_sheet, show_toast,
    };

    fn empty() -> Build {
        Box::new(|_, _| div().into_any_element())
    }

    fn tooltip(cx: &mut TestAppContext, theme: &ResolvedTheme) -> VisualTestContext {
        window(
            cx,
            theme,
            Box::new(|window, cx| {
                div()
                    .p(px(40.))
                    .child(Tooltip::new("Saves the file").build(window, cx))
                    .into_any_element()
            }),
        )
    }

    fn toast(cx: &mut TestAppContext, theme: &ResolvedTheme) -> VisualTestContext {
        let mut cx = window(cx, theme, empty());
        let shown = cx.update(|window, cx| show_toast(Toast::new("Saved"), window, cx));
        assert_eq!(shown, Shown::Ours);
        draw(&mut cx);
        settle(&mut cx);
        draw(&mut cx);
        cx
    }

    fn dialog(cx: &mut TestAppContext, theme: &ResolvedTheme) -> VisualTestContext {
        let mut cx = window(cx, theme, empty());
        let shown = cx.update(|window, cx| {
            open_dialog(window, cx, |dialog, _, _| {
                dialog
                    .title("Title")
                    .child(div().w(px(300.)).h(px(40.)))
                    .buttons(DialogButton::new("OK"), DialogButton::new("Cancel"))
            })
        });
        assert_eq!(shown, Shown::Ours);
        draw(&mut cx);
        settle(&mut cx);
        draw(&mut cx);
        cx
    }

    fn sheet(cx: &mut TestAppContext, theme: &ResolvedTheme) -> VisualTestContext {
        let mut cx = window(cx, theme, empty());
        let shown = cx.update(|window, cx| {
            open_sheet(gpui_base::Placement::Right, window, cx, |sheet, _, _| {
                sheet.title("Sheet")
            })
        });
        assert_eq!(shown, Shown::Ours);
        draw(&mut cx);
        settle(&mut cx);
        draw(&mut cx);
        cx
    }

    /// A layer: how far down it lies, its blur as gpui takes it, how far it
    /// spreads.
    type Layer = (f32, f32, f32);

    /// The two layers of gpui-component's popover without its ring, which
    /// stands for the edge a panel with a stated line has of its own
    /// (`styled.rs`, `popover_shadow`).
    const POPOVER: &[Layer] = &[(4.0, 3.0, -1.0), (2.0, 2.0, -2.0)];

    /// gpui's `shadow_md`, which the connector's tooltip had.
    const TOOLTIP: &[Layer] = &[(4.0, 6.0, -1.0), (2.0, 4.0, -2.0)];

    /// gpui-component's `styled.rs`, `toast_shadow`.
    const TOAST: &[Layer] = &[(10.0, 7.5, -3.0), (4.0, 3.0, -4.0)];

    /// gpui's `shadow_xl`, gpui-component's sheet's and, in its own list, its
    /// dialog's (`dialog/dialog.rs`, `dialog_shadow`).
    const MODAL: &[Layer] = &[(20.0, 25.0, -5.0), (8.0, 10.0, -6.0)];

    /// What a shadow is inked with.
    #[derive(Clone, Copy, Debug)]
    enum Ink {
        /// `colors.shadow`.
        Theme,
        /// Black at 0.1, gpui-component's `SURFACE_SHADOW_INK`.
        Component,
    }

    struct Surface {
        name: &'static str,
        open: fn(&mut TestAppContext, &ResolvedTheme) -> VisualTestContext,
        /// An element that lies in the panel, or on it.
        inner: &'static str,
        layers: &'static [Layer],
        ink: Ink,
        /// Ours where the theme leaves the shadow unstated; elsewhere none is
        /// drawn, as stated.
        silent: &'static [Preset],
    }

    /// The presets that leave the shadow of a popover, a menu and a dialog
    /// unstated.
    const SILENT: &[Preset] = &[Preset::Material3, Preset::Ios13];

    const SURFACES: &[Surface] = &[
        Surface {
            name: "menu",
            open: menu,
            inner: "native-menu-row-0-0",
            layers: POPOVER,
            ink: Ink::Theme,
            silent: SILENT,
        },
        Surface {
            name: "drop-down",
            open: drop_down,
            inner: "native-drop-down-rows",
            layers: POPOVER,
            ink: Ink::Component,
            silent: SILENT,
        },
        Surface {
            name: "tooltip",
            open: tooltip,
            inner: "native-tooltip-text",
            layers: TOOLTIP,
            ink: Ink::Theme,
            silent: &[Preset::Ios13],
        },
        Surface {
            name: "toast",
            open: toast,
            inner: "native-toast",
            layers: TOAST,
            ink: Ink::Component,
            silent: SILENT,
        },
        Surface {
            name: "dialog",
            open: dialog,
            inner: "native-dialog-title",
            layers: MODAL,
            ink: Ink::Component,
            silent: SILENT,
        },
        Surface {
            name: "sheet",
            open: sheet,
            inner: "native-sheet",
            layers: MODAL,
            ink: Ink::Component,
            // The sheet is drawn as `card.container`, whose shadow macOS
            // states as none (measured/macos-rows.md MAC-60.20).
            silent: SILENT,
        },
    ];

    /// The shadows cast by a box on `panel`, as `(layer, colour)`.
    fn shadows_of_box(cx: &mut VisualTestContext, panel: Bounds<Pixels>) -> Vec<(Layer, Hsla)> {
        cx.update(|window, _| {
            let scale = window.scale_factor();
            let centre = panel.center();
            scene_read::scene_shadows(window)
                .into_iter()
                .filter_map(|shadow| {
                    let shape = shadow.shape_bounds;
                    let at = shape.center();
                    let spread = |shape: gpui::ScaledPixels, panel: Pixels| {
                        (shape.0 / scale - f32::from(panel)) / 2.0
                    };
                    let across = spread(shape.size.width, panel.size.width);
                    let down = spread(shape.size.height, panel.size.height);
                    let ours = near(at.x.0 / scale, f32::from(centre.x)) && near(across, down);
                    let y = at.y.0 / scale - f32::from(centre.y);
                    ours.then_some(((y, shadow.blur_radius.0 / scale, across), shadow.color))
                })
                .collect()
        })
    }

    /// Without a native theme a menu casts gpui-component's shadow and its
    /// ring (`styled.rs`, `popover_shadow`).
    #[gpui::test]
    fn a_menu_without_a_theme_casts_components(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_component::init(cx);
            cx.set_reduce_motion(true);
        });
        let mut cx = menu_in(|build| page(cx, build));
        let panel = panel_round(&mut cx, "native-menu-row-0-0").expect("a panel is painted");
        let ring = cx.update(|_, cx| cx.theme().foreground.alpha(0.1));
        let black = gpui::black().opacity(0.1);
        let cast = shadows_of_box(&mut cx, panel);
        let want = [
            ((0.0, 0.0, 1.0), ring),
            ((4.0, 3.0, -1.0), black),
            ((2.0, 2.0, -2.0), black),
        ];
        let as_wanted = cast.len() == want.len()
            && cast.iter().zip(want).all(|((layer, colour), (l, c))| {
                near(layer.0, l.0) && near(layer.1, l.1) && near(layer.2, l.2) && same(*colour, c)
            });
        assert!(as_wanted, "{cast:?}");
    }

    /// The shadow a panel casts where its theme states none goes, while the
    /// panel fades, by the cube of the panel's opacity on top of it, as
    /// gpui-component's (`popover.rs`, `dropdown_popup`; `notification.rs`),
    /// and lies outside the panel alone till the panel covers it: below its
    /// edge what a Gaussian of 3 leaves 3.75 inside a shadow moved 4 down, in
    /// the middle of the first pixel of a test window, whose scale is 2.
    #[gpui::test]
    fn a_fading_panels_shadow_goes_by_the_cube(cx: &mut TestAppContext) {
        let theme = preset_resolved(Preset::Material3, &ThemeContext::light());
        for share in [0.25_f32, 0.5, 1.0] {
            let part = theme.popover.panel.clone();
            let ink = gpui::black();
            let mut cx = window(
                cx,
                &theme,
                Box::new(move |_, _| {
                    let layer = gpui::BoxShadow::new(px(0.), px(4.), ink).blur_radius(px(3.));
                    let frame = crate::widgets::PartFrame::new(&part, "popover.panel")
                        .expect("the panel is drawn")
                        .casting(&part, vec![layer])
                        .shown_by(share)
                        .w(px(100.))
                        .h(px(60.));
                    div().p(px(40.)).flex().child(frame).into_any_element()
                }),
            );
            let cast: Vec<_> = cx.update(|window, _| {
                let shadows = scene_read::scene_shadows(window).into_iter();
                shadows.map(|shadow| shadow.color).collect()
            });
            let want = ink.opacity(share * share.powi(3));
            if share < 1.0 {
                let panel = Bounds::new(point(px(40.), px(40.)), size(px(100.), px(60.)));
                let (below, under) = super::super::cast::cut_shadow(&mut cx, panel);
                // A pixel lies within two tenths of a step of 255 of its
                // quad's colour (`frame/mesh.rs`, `MERGE`).
                let left = 0.894 * want.a;
                assert!(
                    below.is_some_and(|below| (below - left).abs() < 0.2 / 255.0),
                    "at {share}: {below:?} below the panel, not {left}"
                );
                assert!(!under && cast.is_empty(), "at {share}: under the panel");
                continue;
            }
            assert!(
                matches!(cast.as_slice(), [colour] if same(*colour, want)),
                "at {share}: want {}, cast {:?}",
                hex(want),
                cast.iter().map(|c| hex(*c)).collect::<Vec<_>>()
            );
        }
    }

    /// A surface whose theme leaves the shadow unstated casts gpui-component's,
    /// and one whose theme states none casts none.
    #[gpui::test]
    fn a_surface_without_a_stated_shadow_casts_components(cx: &mut TestAppContext) {
        let mut faults = Vec::new();
        for (name, preset, theme) in themes(OTHERS) {
            for surface in SURFACES {
                let what = format!("{name}, {}", surface.name);
                let mut cx = (surface.open)(cx, &theme);
                let Some(inner) = cx.debug_bounds(surface.inner) else {
                    faults.push(format!("{what}: no panel is laid out"));
                    continue;
                };
                crate::widgets::frame::take_casts();
                repaint(&mut cx);
                let ink = match surface.ink {
                    Ink::Theme => crate::hsla(theme.colors.shadow),
                    Ink::Component => gpui::black().opacity(0.1),
                };
                let want: &[Layer] = if surface.silent.contains(&preset) {
                    surface.layers
                } else {
                    &[]
                };
                let cast: Vec<(Layer, Hsla)> = crate::widgets::frame::take_casts()
                    .into_iter()
                    .filter(|(panel, _)| panel.contains(&inner.center()))
                    .flat_map(|(_, shadows)| shadows)
                    .map(|s| {
                        let [y, blur, spread] =
                            [s.offset.y, s.blur_radius, s.spread_radius].map(f32::from);
                        ((y, blur, spread), s.color)
                    })
                    .collect();
                let has = |want: &Layer| {
                    cast.iter().any(|(layer, colour)| {
                        near(layer.0, want.0)
                            && (layer.1 - want.1).abs() < 0.01
                            && near(layer.2, want.2)
                            && same(*colour, ink)
                    })
                };
                if cast.len() != want.len() || !want.iter().all(has) {
                    let got: Vec<_> = cast.iter().map(|(l, c)| (l, hex(*c))).collect();
                    faults.push(format!(
                        "{what}: want {want:?} in {}, cast {got:?}",
                        hex(ink)
                    ));
                }
            }
        }
        assert!(faults.is_empty(), "{}", faults.join("\n"));
    }
}

// ---------------------------------------------------------------------------
// Buttons
// ---------------------------------------------------------------------------

/// A button's fill and its label's colour at rest, under the pointer,
/// pressed and on, by gpui-component's tokens (`button/button.rs`,
/// `ButtonVariant::normal`, `hovered`, `active` and `selected`).
type Tokens = fn(&gpui_component::Theme) -> [(Option<Hsla>, Hsla); 4];

/// Each variant a preset leaves unstated.
const VARIANTS: [(ButtonVariant, Tokens); 3] = [
    (ButtonVariant::Destructive, |t| {
        [
            (Some(t.button_danger), t.button_danger_foreground),
            (Some(t.button_danger_hover), t.button_danger_foreground),
            (Some(t.button_danger_active), t.button_danger_foreground),
            (Some(t.button_danger_active), t.button_danger_foreground),
        ]
    }),
    (ButtonVariant::Outlined, |t| {
        let input = |share| t.input.mix_oklab(gpui::transparent_black(), share);
        [
            (Some(t.input_background()), t.button_foreground),
            (Some(input(0.5)), t.button_foreground),
            (Some(input(0.7)), t.button_foreground),
            (Some(input(0.7)), t.button_foreground),
        ]
    }),
    (ButtonVariant::Link, |t| {
        [
            (None, t.link),
            (None, t.link_hover),
            (None, t.link_active),
            (None, t.link_active),
        ]
    }),
];

/// The presets whose push button has no line that can be seen, where an
/// outlined one has gpui-component's.
const LINELESS: &[&str] = &[
    "Adwaita Dark",
    "Adwaita Light",
    "MacosGoldenGate Dark",
    "MacosGoldenGate Light",
    "MacosMonterey Dark",
    "MacosMonterey Light",
    "MacosTahoe Dark",
    "MacosTahoe Light",
    "Material3 Dark",
    "Material3 Light",
];

/// The line of `button.body` at `query`, its width and colour, where it can
/// be seen.
fn body_line(theme: &ResolvedTheme, query: ButtonQuery) -> Option<(f32, Hsla)> {
    let body = theme.button.body(query);
    let width = crate::stroke_width_of(&body).filter(|width| *width > 0.0)?;
    let colour = crate::stroke_color_of(&body).filter(|colour| colour.a > 0.0)?;
    Some((width, colour))
}

/// What is wrong with the line drawn round the button at `b`, a focus ring in
/// the colours `rings` left out, where it is not `want`, a width and a
/// colour, or none. One in the button's own fill is read as that fill.
fn line_fault(
    cx: &mut VisualTestContext,
    b: Bounds<Pixels>,
    want: Option<(f32, Hsla)>,
    rings: &[Hsla],
) -> Option<String> {
    // Its rect may lie a margin of 1 px inside it.
    let round: Vec<_> = painted(cx)
        .into_iter()
        .filter(|q| {
            let short = f32::from(b.size.width) - f32::from(q.bounds.size.width);
            short.abs() < 2.51 && b.contains(&q.bounds.center())
        })
        .collect();
    let of_the_ring = |c: Hsla| (rings.iter()).any(|ring| same(ring.alpha(1.0), c.alpha(1.0)));
    let lines: Vec<_> = round
        .iter()
        .filter_map(|q| q.line.map(|line| (q.widths[0], line)))
        .filter(|(_, line)| !of_the_ring(*line))
        .collect();
    let right = match want {
        Some((width, colour)) => {
            let filled = |q: &Painted| q.fill.is_some_and(|fill| same(fill, colour));
            lines
                .iter()
                .any(|(w, c)| near(*w, width) && *w > 0.0 && same(*c, colour))
                || lines.is_empty() && round.iter().any(filled)
        }
        None => lines.is_empty(),
    };
    let word = |(width, colour): (f32, Hsla)| format!("{width} px of {}", hex(colour));
    let got: Vec<_> = lines.into_iter().map(word).collect();
    (!right).then(|| format!("want a line {:?}, drawn {got:?}", want.map(word)))
}

/// A window with the button `build` makes, named "b", its glyphs painted
/// where the core lets them be read.
fn button_window(
    base: &TestAppContext,
    theme: &ResolvedTheme,
    build: fn() -> Button,
) -> VisualTestContext {
    let mut app = lettered(base);
    window(
        &mut app,
        theme,
        Box::new(move |_, _| div().p(px(40.)).flex().child(build()).into_any_element()),
    )
}

/// A test app whose glyphs are painted, on the core a glyph is read from.
fn lettered(base: &TestAppContext) -> TestAppContext {
    #[cfg(feature = "gpui-fast")]
    {
        TestAppContext::build_with_text_system(
            base.dispatcher.clone(),
            None,
            std::sync::Arc::new(scene_read::PaintedGlyphs),
        )
    }
    #[cfg(not(feature = "gpui-fast"))]
    {
        base.clone()
    }
}

/// The colours of the letters and marks painted on the button named "b": a
/// path as large as the button, a line's inside its edge, is its frame's.
#[cfg(feature = "gpui-fast")]
fn inks(cx: &mut VisualTestContext) -> Vec<Hsla> {
    let button = bounds(cx, "b").size;
    cx.update(|window, _| {
        let scale = window.scale_factor();
        let inside = |of: gpui::ScaledPixels, whole: Pixels| of < (whole - px(2.51)).scale(scale);
        let glyphs = scene_read::scene_glyphs(window).into_iter().map(|(_, c)| c);
        let paths = scene_read::scene_paths(window)
            .into_iter()
            .filter(|(b, _)| {
                inside(b.size.width, button.width) || inside(b.size.height, button.height)
            })
            .filter_map(|(_, c)| c);
        glyphs.chain(paths).filter(|c| c.a > 0.0).collect()
    })
}

/// A button of `variant` labelled "Go", named "b".
fn button_of(variant: ButtonVariant) -> Button {
    Button::new("b").label("Go").variant(variant)
}

/// A variant the theme has no rule for is not the standard button: it takes
/// gpui-component's colours at rest, under the pointer, pressed and on. Its
/// line is the theme's push button's, an outlined one's 1 px of `input`
/// where that cannot be seen, and a link's none.
#[gpui::test]
fn a_variant_without_a_rule_is_components(cx: &mut TestAppContext) {
    let mut faults = Vec::new();
    let mut lineless = BTreeSet::new();
    for (name, _, theme) in themes(Preset::ALL) {
        for (variant, tokens) in VARIANTS {
            if has_a_rule(&theme, variant) {
                continue;
            }
            let build: fn() -> Button = match variant {
                ButtonVariant::Destructive => || button_of(ButtonVariant::Destructive),
                ButtonVariant::Outlined => || button_of(ButtonVariant::Outlined),
                _ => || button_of(ButtonVariant::Link),
            };
            let on: fn() -> Button = match variant {
                ButtonVariant::Destructive => {
                    || button_of(ButtonVariant::Destructive).toggled(true)
                }
                ButtonVariant::Outlined => || button_of(ButtonVariant::Outlined).toggled(true),
                _ => || button_of(ButtonVariant::Link).toggled(true),
            };
            let mut held = button_window(cx, &theme, on);
            let mut cx = button_window(cx, &theme, build);
            let looks = cx.update(|_, cx| tokens(cx.theme()));
            // The focus a press by the pointer gives, where the theme shows
            // it.
            let by_pointer = crate::widgets::shown_focus(
                &theme,
                false,
                crate::widgets::OwnTrigger::KeyboardOnly,
                |r, s| r.button.body(s),
                crate::widgets::RingHomes::BUTTON,
            );
            let states = [
                ("at rest", NONE),
                ("hovered", HOVER),
                ("pressed", PRESSED | by_pointer),
                ("on", WidgetState::CHECKED),
            ];
            for ((state, flags), (fill, label)) in states.into_iter().zip(looks) {
                let what = format!("{name}, {variant:?} {state}");
                let cx = if state == "on" { &mut held } else { &mut cx };
                let Some(b) = cx.debug_bounds("b") else {
                    faults.push(format!("{what}: not laid out"));
                    continue;
                };
                match state {
                    "hovered" => {
                        cx.simulate_mouse_move(b.center(), None, Modifiers::default());
                    }
                    "pressed" => {
                        let left = gpui::MouseButton::Left;
                        cx.simulate_mouse_down(b.center(), left, Modifiers::default());
                    }
                    _ => {}
                }
                settle(cx);
                draw(cx);
                let line = body_line(&theme, ButtonQuery::from(variant).state(flags));
                let line = match variant {
                    ButtonVariant::Outlined if line.is_none() => {
                        lineless.insert(name.clone());
                        Some((1.0, cx.update(|_, cx| cx.theme().input)))
                    }
                    ButtonVariant::Link => None,
                    _ => line,
                };
                if let Some(fault) = line_fault(cx, b, line, &[]) {
                    faults.push(format!("{what}: {fault}"));
                }
                let on: Vec<Hsla> = painted(cx)
                    .into_iter()
                    .filter(|q| {
                        b.contains(&q.bounds.center())
                            && f32::from(q.bounds.size.width) > f32::from(b.size.width) / 2.0
                    })
                    .filter_map(|q| q.fill)
                    .collect();
                let got: Vec<_> = on.iter().map(|c| hex(*c)).collect();
                match fill.filter(|c| c.a > 0.0) {
                    Some(want) if !on.iter().any(|c| same(*c, want)) => {
                        faults.push(format!("{what}: want {}, filled {got:?}", hex(want)));
                    }
                    None if !on.is_empty() => {
                        faults.push(format!("{what}: want no fill, filled {got:?}"));
                    }
                    _ => {}
                }
                #[cfg(feature = "gpui-fast")]
                {
                    let drawn = inks(cx);
                    if drawn.is_empty() || !drawn.iter().all(|c| same(*c, label)) {
                        let got: Vec<_> = drawn.iter().map(|c| hex(*c)).collect();
                        faults.push(format!("{what}: want {}, lettered {got:?}", hex(label)));
                    }
                }
                #[cfg(not(feature = "gpui-fast"))]
                let _ = label;
            }
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
    let listed: BTreeSet<String> = LINELESS.iter().map(ToString::to_string).collect();
    assert_eq!(lineless, listed, "the presets without a line to be seen");
}

/// The line gpui-component gives an outlined button is dimmed once while the
/// button is disabled: by `button.disabled_opacity`, or by gpui-component's
/// half (`button/button.rs`, `ButtonVariant::disabled`) where the theme dims
/// by its colours alone.
#[gpui::test]
fn an_outlined_buttons_own_line_is_dimmed_once(cx: &mut TestAppContext) {
    let mut faults = Vec::new();
    for (name, _, theme) in themes(Preset::ALL) {
        let off = ButtonQuery::from(ButtonVariant::Outlined).state(WidgetState::DISABLED);
        if body_line(&theme, off).is_some() {
            continue;
        }
        let mut cx = button_window(cx, &theme, || {
            button_of(ButtonVariant::Outlined).disabled(true)
        });
        let share = match theme.button.disabled_opacity {
            Some(opacity) if opacity < 1.0 => opacity,
            _ => 0.5,
        };
        let input = cx.update(|_, cx| cx.theme().input);
        let Some(b) = cx.debug_bounds("b") else {
            faults.push(format!("{name}: not laid out"));
            continue;
        };
        let line = Some((1.0, input.opacity(share)));
        if let Some(fault) = line_fault(&mut cx, b, line, &[]) {
            faults.push(format!("{name}: {fault}"));
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// A link button, which has no line, has the one the focus alone gives the
/// theme's button, under the pointer too; disabled while it has the focus,
/// not the disabled button's.
#[gpui::test]
fn a_link_button_has_the_focuss_line_alone(cx: &mut TestAppContext) {
    let mut faults = Vec::new();
    let mut lined = BTreeSet::new();
    for (name, _, theme) in themes(Preset::ALL) {
        let off = Rc::new(std::cell::Cell::new(false));
        let disabled = off.clone();
        let mut cx = window(
            cx,
            &theme,
            Box::new(move |_, _| {
                let link = button_of(ButtonVariant::Link).disabled(disabled.get());
                div().p(px(40.)).flex().child(link).into_any_element()
            }),
        );
        let at = |state| body_line(&theme, ButtonQuery::from(ButtonVariant::Link).state(state));
        let focus = WidgetState::FOCUS_VISIBLE;
        let of_the_focus = at(focus).filter(|line| Some(*line) != at(NONE));
        if of_the_focus.is_some() {
            lined.insert(name.clone());
        }
        let body = theme.button.body(ButtonVariant::Link);
        let ring = crate::widgets::part_focus(&theme, &body, crate::widgets::RingHomes::BUTTON);
        let rings: Vec<_> = ring
            .iter()
            .flat_map(|(ring, _)| [&ring.stroke, &ring.inner_stroke])
            .filter_map(|stroke| match stroke {
                Stroke::Uniform { color, .. } => Some(crate::hsla(*color)),
                _ => None,
            })
            .collect();
        cx.simulate_keystrokes("tab");
        for state in ["focused", "hovered", "disabled"] {
            let Some(b) = cx.debug_bounds("b") else {
                faults.push(format!("{name}, {state}: not laid out"));
                continue;
            };
            let want = match state {
                "hovered" => {
                    cx.simulate_mouse_move(b.center(), None, Modifiers::default());
                    of_the_focus.and_then(|_| at(focus | HOVER))
                }
                "disabled" => {
                    off.set(true);
                    None
                }
                _ => of_the_focus,
            };
            settle(&mut cx);
            draw(&mut cx);
            if let Some(fault) = line_fault(&mut cx, b, want, &rings) {
                faults.push(format!("{name}, {state}: {fault}"));
            }
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
    let kde = ["KdeBreeze Dark", "KdeBreeze Light"].map(String::from);
    assert_eq!(
        lined,
        kde.into(),
        "the presets whose focus changes the line"
    );
}

/// A toolbar's button under the pointer, in gpui-component's fill, is
/// lettered in its `accent_foreground` (`button/button.rs`, `hovered` of a
/// ghost `ButtonVariant`), where no rule states the label there: material-3
/// states its own.
#[cfg(feature = "gpui-fast")]
#[gpui::test]
fn a_toolbars_label_can_be_read_on_components_fill(cx: &mut TestAppContext) {
    let mut faults = Vec::new();
    for (name, _, theme) in themes(&[Preset::Material3, Preset::Ios13]) {
        let hovered = theme.toolbar.button_label(HOVER);
        let ruled = hovered.from_state.contains(native_theme::TextStated::COLOR);
        assert_eq!(ruled, name.starts_with("Material3"), "{name}");
        let stated = crate::text_color_of(&hovered).expect("the label has a colour");
        let mut cx = button_window(cx, &theme, || Button::new("b").label("Go").toolbar());
        let Some(b) = cx.debug_bounds("b") else {
            faults.push(format!("{name}: not laid out"));
            continue;
        };
        cx.simulate_mouse_move(b.center(), None, Modifiers::default());
        settle(&mut cx);
        draw(&mut cx);
        let own = cx.update(|_, cx| cx.theme().accent_foreground);
        let want = if ruled { stated } else { own };
        let drawn = inks(&mut cx);
        if drawn.is_empty() || !drawn.iter().all(|c| same(*c, want)) {
            let got: Vec<_> = drawn.iter().map(|c| hex(*c)).collect();
            faults.push(format!("{name}: want {}, lettered {got:?}", hex(want)));
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// `theme` with its destructive button the standard one again.
fn without_destructive(mut theme: ResolvedTheme) -> ResolvedTheme {
    use native_theme::{ButtonRule, PartPatch, TextPatch, ThemePatch};
    for state in [NONE, HOVER, PRESSED] {
        let standard = ButtonQuery::default().state(state);
        let rule = ButtonRule::new()
            .variant(ButtonVariant::Destructive)
            .states(state)
            .body(PartPatch::new().fill(theme.button.body(standard).fill))
            .label(TextPatch::new().color(theme.button.label(standard).color));
        theme.apply_patch(&ThemePatch::new().button(rule));
    }
    theme
}

/// Disabled, a variant the theme has no rule for is in the look the theme
/// states for a disabled button, where it states one, else its own colour is
/// dimmed once by `button.disabled_opacity`, as adwaita's would be without
/// its own.
#[gpui::test]
fn a_disabled_variant_without_a_rule_is_dimmed_once(cx: &mut TestAppContext) {
    let mut faults = Vec::new();
    for (name, preset, theme) in themes(Preset::ALL) {
        let theme = match preset {
            Preset::Adwaita => without_destructive(theme),
            _ if has_a_rule(&theme, ButtonVariant::Destructive) => continue,
            _ => theme,
        };
        let query = ButtonQuery::from(ButtonVariant::Destructive);
        let stated = theme.button.body(query.state(WidgetState::DISABLED));
        let mut cx = button_window(cx, &theme, || {
            Button::new("b")
                .label("Go")
                .variant(ButtonVariant::Destructive)
                .disabled(true)
        });
        let danger = cx.update(|_, cx| cx.theme().button_danger);
        let own = if stated.fill == theme.button.body(query).fill {
            let share = theme.button.disabled_opacity.expect("a stated opacity");
            Some(danger.opacity(share))
        } else {
            crate::fill_color(&stated)
        };
        let (Some(want), Some(b)) = (own, cx.debug_bounds("b")) else {
            faults.push(format!("{name}: no fill, or not laid out"));
            continue;
        };
        let on: Vec<Hsla> = quads(&mut cx)
            .into_iter()
            .filter(|q| {
                b.contains(&q.bounds.center())
                    && f32::from(q.bounds.size.width) > f32::from(b.size.width) / 2.0
            })
            .filter_map(|q| q.fill)
            .collect();
        // windows-11 states a transparent one.
        let clear = want.a <= 0.0 && on.is_empty();
        if !clear && !on.iter().any(|c| same(*c, want)) {
            let got: Vec<_> = on.iter().map(|c| hex(*c)).collect();
            faults.push(format!("{name}: want {}, filled {got:?}", hex(want)));
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// A primary button and a toolbar's are filled under the pointer and
/// pressed as gpui-component's (`button/button.rs`, `hovered` and `active`
/// of `ButtonVariant`; a toolbar's a ghost one, `prepare_for_toolbar`)
/// where the theme has no rule for that.
#[gpui::test]
fn a_button_without_a_pointers_rule_answers_as_components(cx: &mut TestAppContext) {
    type Fills = fn(&gpui_component::Theme) -> [Hsla; 2];
    let primary: (_, fn() -> Button, Fills) = (
        BARE,
        || Button::new("b").label("Go").variant(ButtonVariant::Primary),
        |t| [t.button_primary_hover, t.button_primary_active],
    );
    let toolbar: (&[Preset], fn() -> Button, Fills) = (
        BARE,
        || Button::new("b").label("Go").toolbar(),
        |t| {
            let share = if t.mode.is_dark() { 0.5 } else { 1.0 };
            [t.accent.opacity(share), t.button_active]
        },
    );
    let mut faults = Vec::new();
    for (word, (presets, build, tokens)) in [("primary", primary), ("toolbar's", toolbar)] {
        for (name, _, theme) in themes(presets) {
            let mut cx = button_window(cx, &theme, build);
            let Some(b) = cx.debug_bounds("b") else {
                faults.push(format!("{name}, {word}: not laid out"));
                continue;
            };
            let fills = cx.update(|_, cx| tokens(cx.theme()));
            for (state, want) in ["hovered", "pressed"].into_iter().zip(fills) {
                if state == "hovered" {
                    cx.simulate_mouse_move(b.center(), None, Modifiers::default());
                } else {
                    let left = gpui::MouseButton::Left;
                    cx.simulate_mouse_down(b.center(), left, Modifiers::default());
                }
                settle(&mut cx);
                draw(&mut cx);
                let on: Vec<Hsla> = quads(&mut cx)
                    .into_iter()
                    .filter(|q| {
                        b.contains(&q.bounds.center())
                            && f32::from(q.bounds.size.width) > f32::from(b.size.width) / 2.0
                    })
                    .filter_map(|q| q.fill)
                    .collect();
                if !on.iter().any(|c| same(*c, want)) {
                    let got: Vec<_> = on.iter().map(|c| hex(*c)).collect();
                    faults.push(format!(
                        "{name}, {word} {state}: want {}, filled {got:?}",
                        hex(want)
                    ));
                }
            }
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// A link button's label is underlined, 1 px thick, as gpui-component's
/// (`button/button.rs`, `ButtonVariant::underline`).
#[gpui::test]
fn a_link_button_is_underlined(cx: &mut TestAppContext) {
    let mut faults = Vec::new();
    for (name, _, theme) in themes(Preset::ALL) {
        let mut cx = button_window(cx, &theme, || {
            Button::new("b").label("Go").variant(ButtonVariant::Link)
        });
        let link = cx.update(|_, cx| cx.theme().link);
        let lines = cx.update(|window, _| {
            let scale = window.scale_factor();
            scene_read::scene_underlines(window)
                .into_iter()
                .map(|line| (line.thickness.0 / scale, line.color))
                .collect::<Vec<_>>()
        });
        let [(thickness, colour)] = lines.as_slice() else {
            faults.push(format!("{name}: {} underlines", lines.len()));
            continue;
        };
        if !near(*thickness, 1.0) || !same(*colour, link) {
            faults.push(format!("{name}: {thickness} thick in {}", hex(*colour)));
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// The spinner of a loading primary button is drawn in the button's icon's
/// colour, its label's where the icon states none, not in `spinner.fill`,
/// which is the accent on the accent.
#[cfg(feature = "gpui-fast")]
#[gpui::test]
fn a_loading_buttons_spinner_is_in_the_buttons_colour(cx: &mut TestAppContext) {
    let mut faults = Vec::new();
    for (name, _, theme) in themes(Preset::ALL) {
        let query = ButtonQuery::from(ButtonVariant::Primary);
        let icon = theme.button.icon(query);
        let want = if icon.stated.contains(native_theme::IconStated::COLOR) {
            crate::icon_color(&icon)
        } else {
            let Some(label) = crate::text_color_of(&theme.button.label(query)) else {
                faults.push(format!("{name}: no label colour"));
                continue;
            };
            label
        };
        // Without a label: every mark painted is the spinner's.
        let mut cx = button_window(cx, &theme, || {
            Button::new("b")
                .accessibility_label("Go")
                .variant(ButtonVariant::Primary)
                .spinner_icons(None, None)
                .loading(true)
        });
        let drawn = inks(&mut cx);
        // An arc fades out along itself: its colour at any share.
        if drawn.is_empty() || !drawn.iter().all(|c| same(c.alpha(want.a), want)) {
            let got: Vec<_> = drawn.iter().map(|c| hex(*c)).collect();
            faults.push(format!("{name}: want {}, painted {got:?}", hex(want)));
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

// ---------------------------------------------------------------------------
// The table's header
// ---------------------------------------------------------------------------

/// A header of two titles, 90 wide each and 30 high, the first sortable and
/// not sorted, the second not sortable.
fn table(cx: &mut TestAppContext, theme: &ResolvedTheme) -> VisualTestContext {
    window(
        cx,
        theme,
        Box::new(|_, cx| {
            let parts = TableParts::of(cx, gpui_component::Size::Medium);
            let head = div()
                .id("head")
                .debug_selector(|| "head".into())
                .flex()
                .h(px(30.))
                .w(px(180.));
            let sortable = parts.head_cell(0, "Name").on_sort(|_, _, _| {});
            // gpui-component's header cell pads what it holds.
            let cell = || {
                div()
                    .w(px(90.))
                    .h_full()
                    .table_cell_size(gpui_component::Size::Medium)
            };
            parts
                .header(head)
                .child(cell().debug_selector(|| "first".into()).child(sortable))
                .child(cell().child(parts.head_cell(1, "Size")))
                .into_any_element()
        }),
    )
}

/// Where the theme states no line between the titles, one of
/// `table_row_border` ends the first title and one of `border` runs under
/// the header, as gpui-component's table draws them (`table/state.rs`);
/// adwaita, which states the one between the titles transparent (GN-91.3)
/// and shows no grid (`list.grid_shown`, GN-49), has neither.
#[gpui::test]
fn a_header_without_a_stated_line_has_components(cx: &mut TestAppContext) {
    let mut faults = Vec::new();
    for (name, preset, theme) in themes(OTHERS) {
        let want = preset != Preset::Adwaita;
        if want && !unstated(&theme.list.header_separator(NONE), "fill") {
            continue;
        }
        let mut cx = table(cx, &theme);
        let (Some(head), Some(first)) = (cx.debug_bounds("head"), cx.debug_bounds("first")) else {
            faults.push(format!("{name}: no header"));
            continue;
        };
        let (grid, border) = cx.update(|_, cx| (cx.theme().table_row_border, cx.theme().border));
        let painted = quads(&mut cx);
        let has = |want: Hsla, fits: &dyn Fn(Bounds<Pixels>) -> bool| {
            painted
                .iter()
                .any(|q| fits(q.bounds) && q.fill.is_some_and(|c| same(c, want)))
        };
        let close = |a: Pixels, b: Pixels| near(f32::from(a), f32::from(b));
        let between = has(grid, &|b| {
            close(b.right(), first.right()) && close(b.size.width, px(1.))
        });
        let under = has(border, &|b| {
            close(b.bottom(), head.bottom())
                && close(b.size.height, px(1.))
                && close(b.size.width, head.size.width)
        });
        if between != want {
            faults.push(format!("{name}: a line between the titles: {between}"));
        }
        if under != want {
            faults.push(format!("{name}: a line under the header: {under}"));
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// A sortable title not yet sorted ends with gpui-component's icon
/// (`table/state.rs`, `render_sort_icon`) where the theme states no sort
/// arrow, its shape, size and stroke; under kde-breeze, adwaita and the macOS
/// presets (macos-rows.md MAC-CTL-11.4), which state one, with none.
#[gpui::test]
fn an_unsorted_title_shows_that_it_sorts(cx: &mut TestAppContext) {
    let stating = [
        Preset::KdeBreeze,
        Preset::Adwaita,
        Preset::MacosMonterey,
        Preset::MacosTahoe,
        Preset::MacosGoldenGate,
    ];
    let mut faults = Vec::new();
    for (name, preset, theme) in themes(Preset::ALL) {
        let mut cx = table(cx, &theme);
        let icon = cx.debug_bounds("native-sort-unsorted");
        let first = cx.debug_bounds("first");
        let inside = icon
            .zip(first)
            .is_some_and(|(icon, first)| first.contains(&icon.center()));
        if inside == stating.contains(&preset) {
            faults.push(format!("{name}: {icon:?}"));
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

// ---------------------------------------------------------------------------
// The scroll bar
// ---------------------------------------------------------------------------

/// A scroll handle without stated corners is rounded by
/// `layout.corner_radius`, and keeps as far from the groove's ends as from
/// its side at the view's edge, at either end of its way, as gpui-base's
/// (`gpui-base/src/scrollbar.rs`, `ThumbGeometry`).
#[gpui::test]
fn a_scroll_handle_without_stated_corners_is_rounded_and_inset(cx: &mut TestAppContext) {
    let mut faults = Vec::new();
    for (name, _, theme) in themes(OTHERS) {
        if !unstated(&theme.scrollbar.thumb(NONE), "corners") {
            continue;
        }
        let handle = ScrollHandle::new();
        let tracked = handle.clone();
        let mut cx = window(
            cx,
            &theme,
            Box::new(move |_, _| {
                div()
                    .size(px(200.))
                    .child(
                        scroll_area("area", &tracked, div().w_full().h(px(600.)))
                            .mode(gpui_base::ScrollbarMode::Always),
                    )
                    .into_any_element()
            }),
        );
        for (end, offset) in [("top", 0.0), ("bottom", -400.0)] {
            let what = format!("{name}, at the {end}");
            handle.set_offset(point(px(0.), px(offset)));
            draw(&mut cx);
            let track = cx.debug_bounds("native-scroll-bar-vertical-track");
            let thumb = cx.debug_bounds("native-scroll-bar-vertical-thumb");
            let (Some(track), Some(thumb)) = (track, thumb) else {
                faults.push(format!("{what}: no bar"));
                continue;
            };
            let beside = f32::from(track.right() - thumb.right());
            let beyond = f32::from(match end {
                "top" => thumb.top() - track.top(),
                _ => track.bottom() - thumb.bottom(),
            });
            if !near(beside, beyond) {
                faults.push(format!("{what}: {beside} beside, {beyond} beyond"));
            }
            let drawn = quads(&mut cx)
                .into_iter()
                .filter(|q| q.fill.is_some())
                .find(|q| {
                    near(f32::from(q.bounds.left()), f32::from(thumb.left()))
                        && near(f32::from(q.bounds.top()), f32::from(thumb.top()))
                        && near(f32::from(q.bounds.size.width), f32::from(thumb.size.width))
                });
            let radius = drawn.map(|q| q.radius);
            // The stated colour, or gpui-component's own where none is.
            let fill = cx.update(|_, cx| cx.theme().scrollbar_thumb);
            let filled = drawn.and_then(|q| q.fill);
            if !filled.is_some_and(|c| same(c, fill)) {
                let got = filled.map(hex);
                faults.push(format!("{what}: want {}, filled {got:?}", hex(fill)));
            }
            let across = f32::from(thumb.size.width);
            let want = theme.layout.corner_radius.min(across / 2.0);
            if !radius.is_some_and(|radius| near(radius, want)) {
                faults.push(format!("{what}: want a radius of {want}, drawn {radius:?}"));
            }
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

// ---------------------------------------------------------------------------
// The menu's room
// ---------------------------------------------------------------------------

/// Where the theme states no padding above and below a menu's rows, they lie
/// 0.125 rem apart, the separator among them with no margin of its own, as
/// gpui-component's (`menu/popup_menu.rs`, `gap_y_0p5`).
#[gpui::test]
fn a_menus_rows_lie_an_eighth_of_a_rem_apart(cx: &mut TestAppContext) {
    let mut faults = Vec::new();
    for (name, _, theme) in themes(OTHERS) {
        if !unstated(&theme.menu.panel(NONE), "padding") {
            continue;
        }
        let mut cx = menu(cx, &theme);
        let gap = cx.update(|window, _| f32::from(window.rem_size()) * 0.125);
        let boxes = [
            "native-menu-row-0-0",
            "native-menu-row-0-1",
            "native-menu-separator",
            "native-menu-row-0-3",
        ]
        .map(|selector| cx.debug_bounds(selector));
        for pair in boxes.windows(2) {
            let [Some(above), Some(below)] = pair else {
                faults.push(format!("{name}: a row is not laid out"));
                continue;
            };
            let got = f32::from(below.top() - above.bottom());
            if !near(got, gap) {
                faults.push(format!("{name}: want {gap} between rows, laid {got}"));
            }
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// Where the theme states a menu's row neither a height nor a padding above
/// or below its text, it is 1.625 rem high, as gpui-component's
/// (`menu/popup_menu.rs`, `item_height`); at a text scale above 1 at least
/// that high.
#[gpui::test]
fn a_menus_row_without_a_stated_height_has_components(cx: &mut TestAppContext) {
    let mut faults = Vec::new();
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        for scale in [1.0, 3.0] {
            let ctx = ctx.clone().with_text_scale(scale);
            let theme = preset_resolved(Preset::Ios13, &ctx);
            let mut cx = menu(cx, &theme);
            let want = cx.update(|window, _| f32::from(window.rem_size()) * 1.625);
            let row = cx.debug_bounds("native-menu-row-0-0");
            let text = cx.debug_bounds("native-menu-label-0-0");
            let (Some(row), Some(text)) = (row, text) else {
                faults.push(format!("{:?} at {scale}: no row", ctx.scheme));
                continue;
            };
            let [high, line] = [row, text].map(|b| f32::from(b.size.height));
            let right = if scale > 1.0 {
                high >= want - 0.51 && high >= line
            } else {
                near(high, want)
            };
            if !right {
                faults.push(format!(
                    "{:?} at {scale}: want {want}, laid {high} round {line}",
                    ctx.scheme
                ));
            }
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// Without a native theme a menu is gpui-component's `PopupMenu`
/// (`menu/popup_menu.rs`): its panel has no line (`styled.rs`,
/// `popover_style`), its rows lie 0.25 rem inside it and 0.125 rem apart,
/// rounded 0.25 rem less than it, and its separator is a row 2 px high with
/// 0.125 rem more above and below, a line 1 px thick along its foot from the
/// panel's one side to the other.
#[gpui::test]
fn a_menu_without_a_theme_is_components(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_component::init(cx);
        cx.set_reduce_motion(true);
    });
    let mut cx = menu_in(|build| page(cx, build));
    let [first, second, separator, last] = [
        "native-menu-row-0-0",
        "native-menu-row-0-1",
        "native-menu-separator",
        "native-menu-row-0-3",
    ]
    .map(|selector| cx.debug_bounds(selector).expect("the menu is laid out"));
    let panel = panel_round(&mut cx, "native-menu-row-0-0").expect("a panel is painted");
    let (rem, radius, border) = cx.update(|window, cx| {
        let t = cx.theme();
        (f32::from(window.rem_size()), f32::from(t.radius), t.border)
    });
    let space =
        |above: Bounds<Pixels>, below: Bounds<Pixels>| f32::from(below.top() - above.bottom());
    for (what, got, want) in [
        (
            "above the rows",
            f32::from(first.top() - panel.top()),
            0.25 * rem,
        ),
        (
            "before the rows",
            f32::from(first.left() - panel.left()),
            0.25 * rem,
        ),
        (
            "below the rows",
            f32::from(panel.bottom() - last.bottom()),
            0.25 * rem,
        ),
        ("between two rows", space(first, second), 0.125 * rem),
        ("above the separator", space(second, separator), 0.25 * rem),
        (
            "the separator's height",
            f32::from(separator.size.height),
            2.0,
        ),
        ("below the separator", space(separator, last), 0.25 * rem),
        (
            "the separator's width",
            f32::from(separator.size.width),
            f32::from(panel.size.width),
        ),
    ] {
        assert!(near(got, want), "{what}: want {want}, laid {got}");
    }
    let round_panel = quads(&mut cx).into_iter().filter(|q| q.bounds == panel);
    let lines: Vec<_> = round_panel.filter_map(|q| q.line).map(hex).collect();
    assert!(lines.is_empty(), "the panel's line: {lines:?}");
    let drawn: Vec<_> = quads(&mut cx)
        .into_iter()
        .filter(|q| q.bounds == separator)
        .collect();
    let [line] = drawn.as_slice() else {
        panic!("the separator is painted once: {drawn:?}");
    };
    assert_eq!(line.widths, [0.0, 0.0, 1.0, 0.0], "a line along its foot");
    assert_eq!(line.fill, None, "nothing over it");
    assert!(line.line.is_some_and(|c| same(c, border)), "{line:?}");
    cx.simulate_mouse_move(first.center(), None, Modifiers::default());
    settle(&mut cx);
    draw(&mut cx);
    let accent = cx.update(|_, cx| cx.theme().accent);
    let lit = quads(&mut cx)
        .into_iter()
        .find(|q| q.bounds == first && q.fill.is_some_and(|c| same(c, accent)));
    let want = (radius - 0.25 * rem).max(0.0);
    assert!(
        lit.is_some_and(|q| near(q.radius, want)),
        "want {want}, {lit:?}"
    );
}

/// The separator is `separator.thickness` thick, a device pixel at least,
/// where `menu.separator` states no thickness.
#[gpui::test]
fn a_menus_separator_is_as_thick_as_any(cx: &mut TestAppContext) {
    let mut faults = Vec::new();
    for (name, _, theme) in themes(OTHERS) {
        if !unstated(&theme.menu.separator(NONE), "thickness") {
            continue;
        }
        let mut cx = menu(cx, &theme);
        let pixel = cx.update(|window, _| 1.0 / window.scale_factor());
        let line = cx
            .debug_bounds("native-menu-separator")
            .map(|b| f32::from(b.size.height));
        let want = theme.separator.thickness.max(pixel);
        if !line.is_some_and(|line| (line - want).abs() < 0.26) {
            faults.push(format!("{name}: want {want}, laid {line:?}"));
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// Where neither `menu.panel` nor `popover.panel` states a padding, a menu's
/// rows lie 0.25 rem inside its line, as gpui-component's
/// (`menu/popup_menu.rs`, `p_1`): ios-13, its continuous corners, which are
/// no quad, made circular to read the panel by.
#[gpui::test]
fn a_menu_without_a_stated_padding_has_components(cx: &mut TestAppContext) {
    let mut faults = Vec::new();
    for (name, _, mut theme) in themes(&[Preset::Ios13]) {
        for panel in [&theme.menu.panel(NONE), &theme.popover.panel] {
            assert!(unstated(panel, "padding"), "precondition: {name}");
        }
        theme.popover.panel.corners.curve = native_theme::CornerCurve::Circular;
        let mut cx = menu(cx, &theme);
        let room = cx.update(|window, _| f32::from(window.rem_size()) * 0.25);
        let row = cx.debug_bounds("native-menu-row-0-0");
        let panel = panel_round(&mut cx, "native-menu-row-0-0");
        let (Some(row), Some(panel)) = (row, panel) else {
            faults.push(format!("{name}: no menu"));
            continue;
        };
        let line = crate::stroke_width_of(&theme.popover.panel).unwrap_or(0.0);
        for (side, got) in [
            ("above", row.top() - panel.top()),
            ("before", row.left() - panel.left()),
        ] {
            let got = f32::from(got);
            if !near(got, room + line) {
                faults.push(format!("{name}: want {} {side}, laid {got}", room + line));
            }
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

// ---------------------------------------------------------------------------
// Highlights
// ---------------------------------------------------------------------------

/// The radius of the quad filled with the selected highlight whose centre
/// lies in `within`, and the largest it can have.
fn highlight_radius(
    cx: &mut VisualTestContext,
    theme: &ResolvedTheme,
    within: Bounds<Pixels>,
) -> Option<(f32, f32)> {
    radius_in(cx, &theme.list.highlight(SELECTED), within)
}

/// The radius of the quad filled as `part` whose centre lies in `within`,
/// and the largest it can have.
fn radius_in(
    cx: &mut VisualTestContext,
    part: &PartStyle,
    within: Bounds<Pixels>,
) -> Option<(f32, f32)> {
    let fill = crate::fill_color(part)?;
    quads(cx)
        .into_iter()
        .find(|q| q.fill.is_some_and(|c| same(c, fill)) && within.contains(&q.bounds.center()))
        .map(|q| {
            let side = f32::from(q.bounds.size.width.min(q.bounds.size.height));
            (q.radius, side / 2.0)
        })
}

/// A menu's row under the pointer is rounded as gpui-component's, 0.25 rem
/// inside the panel's corners (`menu/popup_menu.rs`, `concentric_radius`),
/// and a side bar's chosen item by the theme's radius (`sidebar/menu.rs`),
/// where the theme states no corners of theirs; macOS's item by its own
/// (MAC-60.14, MAC-CTL-12.1).
#[gpui::test]
fn a_menus_row_and_a_side_bars_item_are_rounded_as_components(cx: &mut TestAppContext) {
    let mut faults = Vec::new();
    for (name, _, theme) in themes(BARE) {
        let mut shown = menu(cx, &theme);
        let Some(row) = shown.debug_bounds("native-menu-row-0-0") else {
            faults.push(format!("{name}: no row"));
            continue;
        };
        shown.simulate_mouse_move(row.center(), None, Modifiers::default());
        settle(&mut shown);
        draw(&mut shown);
        let own = shown.update(|window, cx| {
            let room = f32::from(window.rem_size()) * 0.25;
            (f32::from(cx.theme().radius) - room).max(0.0)
        });
        let radius = radius_in(&mut shown, &theme.menu.item(HOVER), row);
        if !radius.is_some_and(|(radius, most)| near(radius, own.min(most))) {
            faults.push(format!("{name}, a row: want {own}, drawn {radius:?}"));
        }
    }
    for (name, preset, theme) in themes(MACOS_AND_BARE) {
        let chosen = theme.sidebar.item(SELECTED);
        let silent = unstated(&chosen, "corners");
        assert_eq!(silent, BARE.contains(&preset), "precondition: {name}");
        let mut shown = window(
            cx,
            &theme,
            Box::new(|_, _| {
                let side = Sidebar::new("side").item(SidebarItem::new("One").selected(true));
                div().h(px(200.)).child(side).into_any_element()
            }),
        );
        let Some(item) = shown.debug_bounds("native-sidebar-item-0") else {
            faults.push(format!("{name}: no item"));
            continue;
        };
        let own = match crate::radius_of(&chosen) {
            Some(stated) => stated,
            None => shown.update(|_, cx| f32::from(cx.theme().radius)),
        };
        let radius = radius_in(&mut shown, &chosen, item);
        if !radius.is_some_and(|(radius, most)| near(radius, own.min(most))) {
            faults.push(format!("{name}, an item: want {own}, drawn {radius:?}"));
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// The chosen day of a calendar is rounded by `layout.corner_radius` where
/// `list.highlight` states no corners, as gpui-component's
/// (`time/calendar.rs`, `rounded(cx.theme().radius)`), and the calendar lies
/// 0.75 rem inside its popup (`time/date_picker.rs`, `p_3`). The year's
/// field, in a menu's panel, lies in it as a menu's rows do.
#[gpui::test]
fn a_calendar_without_stated_parts_is_components(cx: &mut TestAppContext) {
    let mut faults = Vec::new();
    for (name, _, theme) in themes(OTHERS) {
        let mut cx = calendar(cx, &theme);
        let Some(day) = cx.debug_bounds("native-day-2020-12-16") else {
            faults.push(format!("{name}: no calendar"));
            continue;
        };
        if unstated(&theme.list.highlight(SELECTED), "corners") {
            let radius = highlight_radius(&mut cx, &theme, day);
            let own = theme.layout.corner_radius;
            if !radius.is_some_and(|(radius, most)| near(radius, own.min(most))) {
                faults.push(format!("{name}: want a radius of {own}, drawn {radius:?}"));
            }
        }
        if !unstated(&theme.calendar.popup, "padding") {
            continue;
        }
        let room = cx.update(|window, _| f32::from(window.rem_size()) * 0.75);
        let grid = cx.debug_bounds("native-calendar-grid");
        let panel = panel_round(&mut cx, "native-calendar-grid");
        let (Some(grid), Some(panel)) = (grid, panel) else {
            faults.push(format!("{name}: no panel"));
            continue;
        };
        let got = f32::from(grid.left() - panel.left());
        // Inside the line of the menu's panel the calendar lies in.
        let line = crate::stroke_width_of(&theme.menu.panel(NONE))
            .or_else(|| crate::stroke_width_of(&theme.popover.panel))
            .unwrap_or_default();
        if !near(got, room + line) {
            faults.push(format!(
                "{name}: want {room} and the line's {line} beside the days, laid {got}"
            ));
        }
        let stated = |part: &PartStyle| crate::padding_of(part)[3];
        if stated(&theme.menu.panel(NONE)).is_some() || stated(&theme.popover.panel).is_some() {
            continue;
        }
        click(&mut cx, "native-year");
        let entry = cx.debug_bounds("date-year-entry");
        let panel = cx.debug_bounds("date-year-field");
        let (Some(entry), Some(panel)) = (entry, panel) else {
            faults.push(format!("{name}: no year's field"));
            continue;
        };
        let line = crate::stroke_width_of(&theme.popover.panel).unwrap_or(0.0);
        let (got, want) = (f32::from(entry.left() - panel.left()), room / 3.0 + line);
        if !near(got, want) {
            faults.push(format!("{name}: want {want} beside the year, laid {got}"));
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

// ---------------------------------------------------------------------------
// The number field's steps and the editor's search panel
// ---------------------------------------------------------------------------

/// A step button whose `input.step_arrow` states no colour is lettered in
/// `button.label`'s and filled under the pointer with `input` at 0.4,
/// pressed at 0.6, as gpui-component's (`input/number_input.rs`,
/// `button_hover` and `button_active`), whose `input` is the field's line,
/// and the window's border where that has a colour a side
/// (macos-monterey's in the dark). The presets letter a button and a field
/// alike, so each is made to letter its button red. adwaita states both
/// (gnome.md E22).
#[gpui::test]
fn a_step_button_without_a_stated_arrow_is_components(base: &mut TestAppContext) {
    let mut faults = Vec::new();
    for (name, preset, mut theme) in themes(OTHERS) {
        if preset == Preset::Adwaita {
            continue;
        }
        let red = native_theme::TextPatch::new().color(native_theme::Color::rgb(0.9, 0.1, 0.1));
        let rule = native_theme::ButtonRule::new().label(red);
        theme.apply_patch(&native_theme::ThemePatch::new().button(rule));
        let arrow = theme.input.step_arrow(NONE);
        if arrow.stated.contains(native_theme::IconStated::COLOR) {
            faults.push(format!("{name}: the arrow's colour is stated"));
        }
        let Some(label) = crate::text_color_of(&theme.button.label(NONE)) else {
            faults.push(format!("{name}: no label colour"));
            continue;
        };
        let inks = crate::widgets::text_field::step_inks(&theme);
        if !inks.iter().all(|c| c.is_some_and(|c| same(c, label))) {
            let got = inks.map(|c| c.map(hex));
            faults.push(format!("{name}: want {}, lettered {got:?}", hex(label)));
        }
        let mut cx = window(
            base,
            &theme,
            Box::new(|window, cx| {
                let state = window.use_keyed_state("number", cx, |window, cx| {
                    InputState::new(window, cx).default_value("5")
                });
                div()
                    .p(px(40.))
                    .child(TextField::number(&state))
                    .into_any_element()
            }),
        );
        let line = cx.update(|_, cx| cx.theme().input);
        for selector in ["native-step-up", "native-step-down"] {
            let Some(step) = cx.debug_bounds(selector) else {
                faults.push(format!("{name}: no {selector}"));
                continue;
            };
            cx.simulate_mouse_move(step.center(), None, Modifiers::default());
            for (state, share) in [("hovered", 0.4), ("pressed", 0.6)] {
                if state == "pressed" {
                    let left = gpui::MouseButton::Left;
                    cx.simulate_mouse_down(step.center(), left, Modifiers::default());
                }
                draw(&mut cx);
                let want = line.opacity(share);
                let on: Vec<Hsla> = quads(&mut cx)
                    .into_iter()
                    .filter(|q| {
                        step.contains(&q.bounds.center())
                            && near(f32::from(q.bounds.size.width), f32::from(step.size.width))
                    })
                    .filter_map(|q| q.fill)
                    .collect();
                if !on.iter().any(|c| same(*c, want)) {
                    let got: Vec<_> = on.iter().map(|c| hex(*c)).collect();
                    faults.push(format!(
                        "{name}, {selector} {state}: want {}, filled {got:?}",
                        hex(want)
                    ));
                }
            }
            let left = gpui::MouseButton::Left;
            cx.simulate_mouse_up(step.center(), left, Modifiers::default());
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// No theme has a part for the editor's search panel, so its ground is
/// gpui-component's (`input/search.rs`, `Render for SearchPanel`): filled
/// with `popover`, a line of `border` along its foot, corners half the
/// theme's radius, its rows 0.75 rem inside its sides.
#[gpui::test]
fn the_search_panels_ground_is_components(cx: &mut TestAppContext) {
    let mut faults = Vec::new();
    for (name, _, theme) in themes(Preset::ALL) {
        let held: Rc<RefCell<Option<Entity<EditorState>>>> = Rc::default();
        let kept = held.clone();
        let mut cx = window(
            cx,
            &theme,
            Box::new(move |window, cx| {
                let state = window.use_keyed_state("code", cx, |window, cx| {
                    EditorState::new(window, cx)
                        .default_value("one\ntwo")
                        .searchable(true)
                });
                *kept.borrow_mut() = Some(state.clone());
                div()
                    .w(px(700.))
                    .child(CodeEditor::new(&state, Editor::new(&state)).height(px(300.)))
                    .into_any_element()
            }),
        );
        let state = held.borrow().clone();
        cx.update(|window, cx| {
            if let Some(state) = &state {
                state.update(cx, |state, cx| state.focus(window, cx));
            }
        });
        draw(&mut cx);
        cx.simulate_keystrokes(if cfg!(target_os = "macos") {
            "cmd-f"
        } else {
            "ctrl-f"
        });
        settle(&mut cx);
        draw(&mut cx);
        let panel = cx.debug_bounds("native-search-panel");
        let close = cx.debug_bounds("search-close");
        let (Some(panel), Some(close)) = (panel, close) else {
            faults.push(format!("{name}: no panel"));
            continue;
        };
        let (fill, line, radius) = cx.update(|_, cx| {
            let t = cx.theme();
            (t.popover, t.border, f32::from(t.radius.half()))
        });
        let on: Vec<Painted> = quads(&mut cx)
            .into_iter()
            .filter(|q| {
                let edges = [
                    (q.bounds.left(), panel.left()),
                    (q.bounds.top(), panel.top()),
                    (q.bounds.right(), panel.right()),
                    (q.bounds.bottom(), panel.bottom()),
                ];
                edges
                    .into_iter()
                    .all(|(a, b)| near(f32::from(a), f32::from(b)))
            })
            .collect();
        let filled = on
            .iter()
            .any(|q| q.fill.is_some_and(|c| same(c, fill)) && near(q.radius, radius));
        let lined = on.iter().any(|q| q.line.is_some_and(|c| same(c, line)));
        if !filled || !lined {
            faults.push(format!(
                "{name}: want {} rounded {radius} over {}, painted {on:?}",
                hex(fill),
                hex(line)
            ));
        }
        let room = cx.update(|window, _| f32::from(window.rem_size()) * 0.75);
        let got = f32::from(panel.right() - close.right());
        if !near(got, room) {
            faults.push(format!("{name}: want {room} beside the rows, laid {got}"));
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// The chosen row of a drop-down's list is rounded 4 px less than
/// gpui-component's radius where neither `combo_box.item` nor
/// `list.highlight` states corners, as gpui-component's
/// (`searchable_list/item.rs`: `DROPDOWN_LIST_PADDING` inside the popup's
/// corners).
#[gpui::test]
fn a_drop_downs_row_is_rounded_as_components(cx: &mut TestAppContext) {
    let mut faults = Vec::new();
    for (name, _, theme) in themes(BARE) {
        let silent = [
            theme.combo_box.item(SELECTED),
            theme.list.highlight(SELECTED),
        ]
        .iter()
        .all(|part| unstated(part, "corners"));
        assert!(silent, "precondition: {name}");
        let mut cx = drop_down(cx, &theme);
        let Some(rows) = cx.debug_bounds("native-drop-down-rows") else {
            faults.push(format!("{name}: no list"));
            continue;
        };
        let own = cx.update(|_, cx| (f32::from(cx.theme().radius) - 4.0).max(0.0));
        // The first row alone: the two rows' halves share the list's centre.
        let first = Bounds::new(rows.origin, size(rows.size.width, rows.size.height / 2.));
        let radius = highlight_radius(&mut cx, &theme, first);
        if !radius.is_some_and(|(radius, most)| near(radius, own.min(most))) {
            faults.push(format!("{name}: want a radius of {own}, drawn {radius:?}"));
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}
