//! Every control the keyboard reaches shows its focus, under every preset, scheme and contrast
//! level.
//!
//! A control of which no part states a focus has the theme's `focus_ring` round it. Where a part
//! states one, or that it has none, the toolkit draws no ring of its own accord: then a part of the
//! control states a ring that is drawn, or a line or a fill of a part changes with the focus
//! (Breeze's switch and check box, and a view's chosen row against the same row in a view without
//! the focus), or the current item has a frame.
//!
//! A menu's entries and a menu bar's titles are not here: their current one is the highlighted one,
//! asked with `HOVER` and `OPEN`.

use super::*;
use crate::geometry::Stroke;
use crate::query::{ButtonQuery, CalendarQuery, ListQuery, Scheme, TabQuery, TabVariant};
use crate::style::{FocusIndicator, PartStated};
use crate::widgets::toolbar::ToolbarButtonFocus;
use crate::{Contrast, Preset, ResolvedTheme, Theme, ThemeContext};

const KEYS: WidgetState = WidgetState::FOCUSED.union(WidgetState::FOCUS_VISIBLE);

/// A control whose parts state that they have no ring and whose focus nothing else of them shows,
/// with the row that says so.
const NO_RING: &[(Preset, &str, &str)] = &[
    // The caret alone shows it.
    (Preset::Adwaita, "text area", "gnome.md 3.17; GN-40"),
    // A chosen segment has the focus's line already, and a segment has no ring.
    (
        Preset::KdeBreeze,
        "chosen segment",
        "kde-more.md K21, K24, K33",
    ),
    // The keys pass a plain card by.
    (Preset::KdeBreeze, "card", "kde-more.md K1295"),
    (Preset::Windows11, "card", "windows.md E141"),
    // AppKit draws no ring round a list; what a chosen row of a source list becomes without the
    // focus, as a table's turns grey, is not read.
    (Preset::MacosMonterey, "side bar", "macos-rows.md MAC-30.3"),
    (Preset::MacosTahoe, "side bar", "macos-rows.md MAC-30.3"),
    (
        Preset::MacosGoldenGate,
        "side bar",
        "macos-rows.md MAC-30.3",
    ),
];

/// A control in one look: its name, its parts there and with the keyboard's focus, and the frame
/// of its current item.
struct Control {
    name: &'static str,
    parts: Vec<[PartStyle; 2]>,
    frame: Option<PartStyle>,
}

/// Each control of `theme` the keyboard reaches, in each look a focused one of it can have.
fn controls(theme: &ResolvedTheme) -> Vec<Control> {
    let (none, checked, selected) = (
        WidgetState::NONE,
        WidgetState::CHECKED,
        WidgetState::SELECTED,
    );
    let mut all = Vec::new();
    let mut add = |name, parts: &[&dyn Fn(WidgetState) -> PartStyle], looks: &[WidgetState]| {
        for &look in looks {
            all.push(Control {
                name,
                parts: parts
                    .iter()
                    .map(|part| [part(look), part(look | KEYS)])
                    .collect(),
                frame: None,
            });
        }
    };
    for variant in [
        ButtonVariant::Standard,
        ButtonVariant::Primary,
        ButtonVariant::Destructive,
        ButtonVariant::Flat,
    ] {
        let body = |state| {
            theme
                .button
                .body(ButtonQuery::new(state).variant(ButtonKind {
                    variant,
                    ..ButtonKind::default()
                }))
        };
        add("button", &[&body], &[none, checked]);
    }
    add("text field", &[&|s| theme.input.field(s)], &[none]);
    add("text area", &[&|s| theme.text_area.field(s)], &[none]);
    add(
        "check box",
        &[&|s| theme.checkbox.container(s), &|s| {
            theme.checkbox.indicator(s)
        }],
        &[none, checked],
    );
    add(
        "radio button",
        &[&|s| theme.radio.container(s), &|s| theme.radio.indicator(s)],
        &[none, checked],
    );
    add(
        "switch",
        &[
            &|s| theme.switch.container(s),
            &|s| theme.switch.track(s),
            &|s| theme.switch.thumb(s),
        ],
        &[none, checked],
    );
    add(
        "slider",
        &[
            &|s| theme.slider.container(s),
            &|s| theme.slider.track(s),
            &|s| theme.slider.active_track(s),
            &|s| theme.slider.thumb(s),
        ],
        &[none],
    );
    add("combo box", &[&|s| theme.combo_box.field(s)], &[none]);
    for variant in [TabVariant::Standard, TabVariant::Document] {
        let bar = |state| theme.tab.bar(TabQuery::new(state).variant(variant));
        let tab = |state| theme.tab.tab(TabQuery::new(state).variant(variant));
        let line = |state| theme.tab.indicator(TabQuery::new(state).variant(variant));
        add("tab", &[&bar, &tab, &line], &[selected]);
    }
    for (name, look) in [("segment", none), ("chosen segment", selected)] {
        add(
            name,
            &[
                &|s| theme.segmented_control.track(s),
                &|s| theme.segmented_control.segment(s),
                &|s| theme.segmented_control.indicator(s),
            ],
            &[look],
        );
    }
    if theme.toolbar.button_focus != Some(ToolbarButtonFocus::Never) {
        add(
            "tool button",
            &[&|s| theme.toolbar.button(s)],
            &[none, checked],
        );
    }
    // Each item takes the focus, the bar none.
    add(
        "breadcrumb's item",
        &[&|s| theme.breadcrumb.item(s)],
        &[none],
    );
    add(
        "expander",
        &[&|s| theme.expander.container(s), &|s| {
            theme.expander.header(s)
        }],
        &[none],
    );
    add("card", &[&|s| theme.card.container(s)], &[none]);
    add("link", &[&|s| theme.link.container(s)], &[none]);
    add(
        "calendar",
        &[&|s| theme.calendar.day(CalendarQuery::new(s))],
        &[none, selected],
    );
    let without = WidgetState::UNFOCUSED_VIEW;
    for variant in [ListVariant::Plain, ListVariant::Table] {
        let query = |state| {
            ListQuery::new(state).variant(ListKind {
                variant,
                alternate: false,
            })
        };
        let view = |state| theme.list.container(query(state));
        let row = |state| theme.list.row(query(selected | state));
        let highlight = |state| theme.list.highlight(query(selected | state));
        all.push(Control {
            name: "list",
            parts: vec![
                [view(without), view(KEYS)],
                [row(without), row(KEYS)],
                [highlight(without), highlight(KEYS)],
            ],
            frame: Some(theme.list.item_focus(query(selected | KEYS))),
        });
    }
    let view = |state| theme.sidebar.container(state);
    let item = |state| theme.sidebar.item(selected | state);
    all.push(Control {
        name: "side bar",
        parts: vec![[view(without), view(KEYS)], [item(without), item(KEYS)]],
        frame: Some(theme.sidebar.item_focus(selected | KEYS)),
    });
    all
}

/// Whether `stroke` draws anything.
fn drawn(stroke: &Stroke) -> bool {
    match stroke {
        Stroke::None => false,
        Stroke::Uniform { width, color, .. } => *width > 0.0 && color.a > 0.0,
        Stroke::Complex(sides) => [&sides.top, &sides.right, &sides.bottom, &sides.left]
            .into_iter()
            .any(|side| side.width > 0.0 && side.paint != Paint::None),
    }
}

fn ring_drawn(ring: &FocusIndicator) -> bool {
    drawn(&ring.stroke) || drawn(&ring.inner_stroke)
}

/// Why nothing of `control` shows the focus; `None` where something does.
fn hidden(theme: &ResolvedTheme, control: &Control) -> Option<&'static str> {
    let stated = control
        .parts
        .iter()
        .any(|[_, focused]| focused.stated.contains(PartStated::FOCUS));
    if !stated {
        return (!ring_drawn(&theme.focus_ring)).then_some("the theme's own ring draws nothing");
    }
    let shown = control.parts.iter().any(|[rest, focused]| {
        focused.focus.as_deref().is_some_and(ring_drawn)
            || focused.stroke != rest.stroke
            || focused.fill != rest.fill
    });
    let framed = control
        .frame
        .as_ref()
        .is_some_and(|frame| drawn(&frame.stroke) || frame.fill != Paint::None);
    (!shown && !framed)
        .then_some("its parts state that they have no ring, and none of them changes")
}

#[test]
fn every_control_the_keyboard_reaches_shows_its_focus() {
    let mut lost = Vec::new();
    let mut used = vec![false; NO_RING.len()];
    for &preset in Preset::ALL {
        for scheme in [Scheme::Light, Scheme::Dark] {
            for contrast in [Contrast::Normal, Contrast::Increased, Contrast::High] {
                let ctx = ThemeContext::default()
                    .with_scheme(scheme)
                    .with_contrast(contrast);
                let theme = Theme::preset(preset).resolve(&ctx);
                for control in controls(&theme) {
                    let Some(why) = hidden(&theme, &control) else {
                        continue;
                    };
                    let named = NO_RING
                        .iter()
                        .position(|&(at, name, _)| at == preset && name == control.name);
                    match named.and_then(|index| used.get_mut(index)) {
                        Some(used) => *used = true,
                        None => {
                            let name = control.name;
                            lost.push(format!("{preset:?} {scheme:?} {contrast:?} {name}: {why}"));
                        }
                    }
                }
            }
        }
    }
    lost.dedup();
    assert!(lost.is_empty(), "{}", lost.join("\n"));
    let stale: Vec<_> = NO_RING.iter().zip(used).filter(|(_, used)| !used).collect();
    assert!(stale.is_empty(), "exceptions nothing needs: {stale:?}");
}
