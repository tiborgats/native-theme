//! The corners of a control's focus ring: the ring's own where the theme
//! states them (`FocusIndicator::corners`, windows-11's switch, windows.md
//! E134), else those of the part it lies round, grown by the ring's offset;
//! its far edge concentric; a click's focus and a key's. Read from the
//! painted quads on both cores.

use gpui_base::TimeFieldState;
use gpui_component::IndexPath;
use gpui_component::input::{Input, InputState, Textarea, TextareaState};
use gpui_component::searchable_list::SearchableVec;
use native_theme::{ButtonQuery, PartStyle, ResolvedTheme, StyleQuery, WidgetState};

use super::*;
use crate::widgets::{Button, DropDown, DropDownState, Expander, ExpanderItem, TextField};

/// A control's part at a state.
type PartAt = fn(&ResolvedTheme, WidgetState) -> PartStyle;

/// A control in a frame, how it is built, the part its ring lies round and
/// the homes of the part's own ring.
type Case = (&'static str, fn() -> Build, PartAt, RingHomes);

/// The title row of an expander's one closed item, which meets its frame at
/// every corner: rounded at least as the frame is inside its line.
fn title_in_its_frame(r: &ResolvedTheme, state: WidgetState) -> PartStyle {
    let title = r.expander.header(StyleQuery::new(state));
    let frame = r.expander.container(WidgetState::NONE);
    let line = crate::stroke_width_of(&frame).unwrap_or_default();
    let round = frame.stated.contains(native_theme::PartStated::CORNERS);
    let outer = match crate::widgets::ring_corners(&frame.corners, "expander.container") {
        Ok(radii) if round => radii.map(|radius| Some((radius - line).max(0.0))),
        _ => [None; 4],
    };
    match crate::widgets::list_row::meeting(title.clone(), [0.0; 4], outer) {
        Ok(rounded) => rounded,
        Err(_) => title,
    }
}

const CASES: [Case; 8] = [
    (
        "text field",
        || {
            Box::new(|window, cx| {
                let state = window.use_keyed_state("state", cx, |window, cx| {
                    InputState::new(window, cx).default_value("Text")
                });
                TextField::input(&state, Input::new(&state)).into_any_element()
            })
        },
        |r, s| r.input.field(s),
        RingHomes::INPUT,
    ),
    (
        "text area",
        || {
            Box::new(|window, cx| {
                let state = window.use_keyed_state("state", cx, |window, cx| {
                    TextareaState::new(window, cx).default_value("Text")
                });
                TextField::area(&state, Textarea::new(&state)).into_any_element()
            })
        },
        |r, s| r.text_area.field(s),
        RingHomes::TEXT_AREA,
    ),
    (
        "number field",
        || {
            Box::new(|window, cx| {
                let state = window.use_keyed_state("state", cx, |window, cx| {
                    InputState::new(window, cx).default_value("12")
                });
                TextField::number(&state).into_any_element()
            })
        },
        |r, s| r.input.field(s),
        RingHomes::INPUT,
    ),
    (
        "time field",
        || {
            Box::new(|window, cx| {
                let state = window.use_keyed_state("state", cx, TimeFieldState::new);
                TextField::time(&state).into_any_element()
            })
        },
        |r, s| r.input.field(s),
        RingHomes::INPUT,
    ),
    (
        "button",
        || Box::new(|_, _| Button::new("button").label("Save").into_any_element()),
        |r, s| r.button.body(ButtonQuery::new(s)),
        RingHomes::BUTTON,
    ),
    (
        "drop-down",
        || {
            Box::new(|window, cx| {
                let state = window.use_keyed_state("state", cx, |window, cx| {
                    let items = SearchableVec::new(vec!["One", "Two"]);
                    DropDownState::new(items, vec![IndexPath::default()], window, cx)
                });
                DropDown::new(&state).id("dd").into_any_element()
            })
        },
        |r, s| r.combo_box.field(s),
        RingHomes::COMBO_BOX,
    ),
    (
        "expander",
        || {
            Box::new(|_, _| {
                Expander::new("expander")
                    .item(ExpanderItem::new("Details").child("Content"))
                    .into_any_element()
            })
        },
        title_in_its_frame,
        RingHomes::EXPANDER,
    ),
    (
        "switch",
        || {
            Box::new(|_, _| {
                crate::widgets::Switch::new("switch")
                    .label("On")
                    .into_any_element()
            })
        },
        // Round the whole control where the theme rings that (windows-11).
        |r, s| {
            let whole = r.switch.container(s);
            if whole.stated.contains(native_theme::PartStated::FOCUS) {
                whole
            } else {
                r.switch.track(s)
            }
        },
        RingHomes::SWITCH,
    ),
];

/// The corners of the ring's band: the widest border painted in its box.
fn ring_radii(cx: &mut VisualTestContext) -> Option<([f32; 4], [f32; 2])> {
    let ring = cx.debug_bounds(FOCUS_RING_SELECTOR)?;
    cx.update(|window, _| {
        let scale = window.scale_factor();
        let want = ring.scale(scale);
        scene_quads(window)
            .into_iter()
            .rfind(|q| q.bounds == want && q.border_widths.top.0 > 0.0)
            .map(|q| {
                let c = q.corner_radii;
                (
                    [c.top_left, c.top_right, c.bottom_right, c.bottom_left].map(|r| r.0 / scale),
                    [ring.size.width, ring.size.height].map(f32::from),
                )
            })
    })
}

#[gpui::test]
fn a_ring_has_its_parts_corners(cx: &mut TestAppContext) {
    for preset in [
        Preset::Adwaita,
        Preset::Material3,
        Preset::Windows11,
        Preset::MacosTahoe,
        Preset::MacosGoldenGate,
    ] {
        let mut r = preset_resolved(preset, &ThemeContext::light());
        // macOS' buttons are out of the Tab order, and ringed in it.
        r.button.takes_tab = Some(true);
        for (name, build, part, homes) in CASES {
            for by_key in [true, false] {
                let what = format!("{preset:?}, {name}, by a key: {by_key}");
                let mut app = cx.clone();
                let built = build();
                let cx = window_with_preset_resolved(
                    &mut app,
                    &r,
                    Box::new(move |window, cx| {
                        div()
                            .p(px(20.))
                            .child(
                                div()
                                    .debug_selector(|| "control".into())
                                    .w(px(200.))
                                    .child(built(window, cx)),
                            )
                            .into_any_element()
                    }),
                );
                redraw(cx);
                if by_key {
                    // The last input a key's, the focus given as Tab does.
                    cx.simulate_keystrokes("right");
                    focus_next(cx);
                } else {
                    let control = bounds(cx, "control");
                    cx.simulate_click(centre(control), Modifiers::default());
                }
                // A ring that comes over a transition (adwaita's) is there.
                super::button::settle(cx);
                let state = crate::widgets::focus_state(by_key);
                let part = part(&r, state);
                let Some((radii, size)) = ring_radii(cx) else {
                    // An expander's title is ringed by its own ring alone,
                    // and a part may state that it has none (windows-11's
                    // fields, adwaita's text area).
                    let own = part.stated.contains(native_theme::PartStated::FOCUS);
                    let none = own && part.focus.is_none() || name == "expander" && !own;
                    assert!(!by_key || none, "{what}: no ring");
                    continue;
                };
                let Some((focus, _)) = crate::widgets::part_focus(&r, &part, homes) else {
                    panic!("{what}: a ring the theme states none of");
                };
                let native_theme::Stroke::Uniform { width, .. } = focus.stroke else {
                    panic!("precondition: {what}: {:?}", focus.stroke);
                };
                // The corners of the ring's base line.
                let base = match &focus.corners {
                    Some(own) => crate::widgets::ring_corners(own, name),
                    None if part.stated.contains(native_theme::PartStated::CORNERS) => {
                        crate::widgets::ring_corners(&part.corners, name)
                            .map(|c| c.map(|radius| radius + focus.offset))
                    }
                    None => Ok([focus.offset; 4]),
                };
                // gpui rounds by no more than half the shorter side.
                let half = size.into_iter().fold(f32::MAX, f32::min) / 2.0;
                let want = base.map(|c| c.map(|radius| (radius.max(0.0) + width).min(half)));
                assert_eq!(Ok(radii), want, "{what}");
            }
        }
    }
}
