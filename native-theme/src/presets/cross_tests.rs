//! What several presets state of one field, each against the row that gives it, and which presets
//! state none of it.

use crate::color::Color;
use crate::geometry::{Corners, Edges, Stroke};
use crate::layout::{ContextMenuDismissal, TitleAlign, TitlePlacement};
use crate::motion::{PanelUnroll, Timing, Transition};
use crate::paint::Paint;
use crate::preset::{Preset, Theme};
use crate::query::{Contrast, Direction, MotionPreference, Scheme, ThemeContext, WidgetState};
use crate::reader::SystemOverrides;
use crate::style::{FocusTravel, FocusTrigger, PartStated, PartStyle};
use crate::widgets::{ButtonInteraction, MarkReveal, ResolvedTheme, SliderInteraction};

/// The macOS presets, oldest first.
const MACOS: [Preset; 3] = [
    Preset::MacosMonterey,
    Preset::MacosTahoe,
    Preset::MacosGoldenGate,
];

/// Every preset, each in both schemes.
fn every_theme() -> Vec<(Preset, ResolvedTheme)> {
    Preset::ALL
        .iter()
        .flat_map(|&preset| {
            [ThemeContext::light(), ThemeContext::dark()]
                .map(|ctx| (preset, Theme::preset(preset).resolve(&ctx)))
        })
        .collect()
}

/// How a button and a slider answer the keys and the pointer: WinUI's (windows.md E144, E145),
/// AppKit's (macos-rows.md F2F-2.1, F2I-9.1, MAC-48.2), GTK's (gnome-rows.md GN-89.25, GN-89.26,
/// GN-92.6) and Qt's, each preset its own, the phones' none. Unstated, a connector ran its
/// toolkit's: the page keys moved a slider on Windows, and a click gave a button on macOS the focus.
#[test]
fn windows_and_macos_state_their_interactions() {
    for (preset, theme) in every_theme() {
        let want = match preset {
            Preset::Windows11 => Some((
                ButtonInteraction::WinUiButton,
                SliderInteraction::WinUiSlider,
            )),
            Preset::Adwaita => Some((ButtonInteraction::GtkButton, SliderInteraction::GtkScale)),
            Preset::KdeBreeze => Some((
                ButtonInteraction::QAbstractButton,
                SliderInteraction::QSlider,
            )),
            _ if MACOS.contains(&preset) => {
                Some((ButtonInteraction::NsButton, SliderInteraction::NsSlider))
            }
            _ => None,
        };
        let stated = theme.button.interaction.zip(theme.slider.interaction);
        assert_eq!(stated, want, "{preset:?}");
        let tab = match preset {
            Preset::Windows11 | Preset::Adwaita | Preset::KdeBreeze => Some(true),
            _ if MACOS.contains(&preset) => Some(false),
            _ => None,
        };
        assert_eq!(theme.button.takes_tab, tab, "{preset:?}");
    }
}

/// The focus ring comes in from outside its place: GNOME's line from nothing (gnome-rows.md
/// GN-84.13), macOS' wash shrinking onto the control (macos-rows.md MAC-60.41, MAC-16.2), on every
/// ring of theirs, a field's too; no source reads it of the others.
#[test]
fn rings_travel_in() {
    for (preset, theme) in every_theme() {
        let want = match preset {
            Preset::Adwaita => Some(FocusTravel::new(4.0, 6.0)),
            _ if MACOS.contains(&preset) => Some(FocusTravel::new(10.7, 0.0)),
            _ => None,
        };
        assert_eq!(theme.focus_ring.travel, want, "{preset:?}");
        let field = theme.input.field(WidgetState::NONE).focus;
        if let Some(ring) = field {
            assert_eq!(ring.travel, want, "{preset:?}");
        }
    }
}

/// A switch's marks of one preset: its bar when on and its ring when off, each mark's size, corners
/// and distance from its end of the track, and its paint for off, on and a disabled on switch.
type Marks = [Option<([f32; 2], f32, Edges, [Option<Color>; 3])>; 2];

/// What a switch draws to tell on and off without colour: GNOME's bar and ring in both states
/// (gnome-rows.md GN-83.24, GN-84.22), macOS' bar in an on switch, a disabled one too from 26 on
/// (macos-rows.md MAC-53.2, MAC-56.3), and its ring in one that is off (MAC-63.8, MAC-65.44).
/// Without the marks the connectors drew their own, or none.
#[test]
fn the_switch_marks_are_stated() {
    let states = [
        WidgetState::NONE,
        WidgetState::CHECKED,
        WidgetState::CHECKED | WidgetState::DISABLED,
    ];
    let white = Color::from_srgb8(0xff, 0xff, 0xff, 0xff);
    let golden_gate = Color::from_srgb8(0xfc, 0xfc, 0xfc, 0xff);
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        let text = match ctx.scheme {
            Scheme::Light => Color::from_srgb8(0x00, 0x00, 0x06, 0xcc),
            Scheme::Dark => white,
        };
        for &preset in Preset::ALL {
            let theme = Theme::preset(preset).resolve(&ctx);
            let left = |inset| Edges::new(0.0, 0.0, 0.0, inset);
            let gnome = [Some(text), Some(white), Some(white)];
            let want: Marks = match preset {
                Preset::Adwaita => [
                    Some(([2.0, 12.0], 1.0, left(12.0), gnome)),
                    Some(([10.0, 10.0], 5.0, Edges::new(0.0, 8.0, 0.0, 0.0), gnome)),
                ],
                Preset::MacosMonterey => {
                    let ring = match ctx.scheme {
                        Scheme::Light => Color::from_srgb8(0x00, 0x00, 0x00, 0x54),
                        Scheme::Dark => Color::from_srgb8(0xff, 0xff, 0xff, 0x54),
                    };
                    let right = Edges::new(0.0, 8.0, 0.0, 0.0);
                    [
                        Some(([1.0, 6.0], 0.0, left(10.0), [None, Some(white), None])),
                        Some(([6.0, 6.0], 3.0, right, [Some(ring), None, None])),
                    ]
                }
                Preset::MacosTahoe | Preset::MacosGoldenGate => {
                    let (tahoe, ring) = match ctx.scheme {
                        Scheme::Light => (white, Color::from_srgb8(0x00, 0x00, 0x00, 0x42)),
                        Scheme::Dark => (
                            Color::from_srgb8(0xfe, 0xfe, 0xfe, 0xff),
                            Color::from_srgb8(0xff, 0xff, 0xff, 0x3f),
                        ),
                    };
                    let bar = match preset {
                        Preset::MacosTahoe => tahoe,
                        _ => golden_gate,
                    };
                    let right = Edges::new(0.0, 9.0, 0.0, 0.0);
                    [
                        Some(([2.0, 8.0], 1.0, left(11.0), [None, Some(bar), Some(bar)])),
                        Some(([6.0, 6.0], 3.0, right, [Some(ring), None, None])),
                    ]
                }
                _ => [None, None],
            };
            // the width of the ring's line
            let line = match preset {
                Preset::MacosMonterey => 1.0,
                Preset::MacosTahoe | Preset::MacosGoldenGate => 1.5,
                _ => 2.0,
            };
            let marks: [[PartStyle; 3]; 2] = [
                states.map(|state| theme.switch.on_mark(state)),
                states.map(|state| theme.switch.off_mark(state)),
            ];
            for (styles, want) in marks.iter().zip(want) {
                for (index, style) in styles.iter().enumerate() {
                    let paint = match (&style.fill, &style.stroke) {
                        (Paint::Solid(color), Stroke::None) => Some(*color),
                        (Paint::None, Stroke::Uniform { width, color, .. }) if *width == line => {
                            Some(*color)
                        }
                        _ => None,
                    };
                    let Some((size, radius, margin, paints)) = want else {
                        assert_eq!(style, &PartStyle::default(), "{preset:?}");
                        continue;
                    };
                    assert_eq!(style.min_size, size.map(Some), "{preset:?}");
                    assert_eq!(style.corners, Corners::uniform(radius), "{preset:?}");
                    assert_eq!(style.margin, margin, "{preset:?}");
                    assert_eq!(
                        Some(paint),
                        paints.get(index).copied(),
                        "{preset:?} {index}"
                    );
                }
            }
        }
    }
}

/// What a menu cut to its window scrolls by: Breeze's scroller one item every 50 ms (kde-more.md
/// K1005), a page key of GTK's menu 0.9 of its view (gnome-rows.md GN-89.15). Without them each
/// connector held numbers of its own.
#[test]
fn a_cut_menus_steps_are_stated() {
    for (preset, theme) in every_theme() {
        let want = match preset {
            Preset::KdeBreeze => (Some(50), None),
            Preset::Adwaita => (None, Some(0.9)),
            _ => (None, None),
        };
        let menu = &theme.menu;
        assert_eq!((menu.scroll_step_ms, menu.page_scroll), want, "{preset:?}");
    }
}

/// `pick`'s value of each macOS preset in both schemes, and none in every other preset.
fn stated_by_macos<T: Copy + PartialEq + std::fmt::Debug>(
    want: [T; 3],
    pick: impl Fn(&ResolvedTheme) -> Option<T>,
) {
    for (preset, theme) in every_theme() {
        let want = MACOS
            .iter()
            .zip(want)
            .find_map(|(macos, want)| (*macos == preset).then_some(want));
        assert_eq!(pick(&theme), want, "{preset:?}");
    }
}

/// A ring the keyboard showed is there again with its window on Windows (windows-rows.md W-147) and
/// is gone under KDE (kde-more.md K949, K1009, K1010); a press on the control takes it away on
/// Windows (windows-rows.md W-51, W-167) and leaves it under KDE (kde-more.md K949, K961) and, where
/// it was read, on a slider's knob and an editable combo box's arrow, under GNOME (gnome-rows.md
/// GN-93.3, GN-92.28). No other preset has a row for either, and nothing is stated beside an
/// indicator every focus shows. KDE's line under an expander's title is drawn for the focus itself
/// (K201), and no window made active again was read of it.
#[test]
fn a_keyboard_ring_s_return_with_its_window_and_its_stay_at_a_press_are_the_platform_s() {
    for (preset, theme) in every_theme() {
        let (returns, kept) = match preset {
            Preset::Windows11 => (Some(true), Some(false)),
            Preset::KdeBreeze => (Some(false), Some(true)),
            _ => (None, None),
        };
        let none = WidgetState::NONE;
        let on = |part: PartStyle| part.focus.as_deref().cloned();
        let gnome = (preset == Preset::Adwaita).then_some(true);
        for ring in [
            on(theme.slider.thumb(none)),
            theme.combo_box.edit_arrow_focus.clone(),
        ]
        .into_iter()
        .flatten()
        {
            assert_eq!(ring.kept_at_press, kept.or(gnome), "{preset:?} {ring:?}");
        }
        let rings = [
            Some(theme.focus_ring.clone()),
            theme.combo_box.edit_focus.clone(),
            on(theme.button.body(none)),
            on(theme.checkbox.container(none)),
            on(theme.checkbox.indicator(none)),
            on(theme.radio.container(none)),
            on(theme.radio.indicator(none)),
            on(theme.slider.container(none)),
            on(theme.input.field(none)),
            on(theme.text_area.field(none)),
            on(theme.combo_box.field(WidgetState::FOCUS_VISIBLE)),
            on(theme.segmented_control.segment(none)),
            on(theme.sidebar.item(none)),
            on(theme.tab.tab(WidgetState::SELECTED)),
            on(theme.list.row(none)),
            on(theme.switch.container(none)),
            on(theme.switch.track(none)),
        ];
        for ring in rings.into_iter().flatten() {
            let keyboard = ring.trigger == Some(FocusTrigger::KeyboardOnly);
            let want = (returns.filter(|_| keyboard), kept.filter(|_| keyboard));
            let stated = (ring.returns_with_window, ring.kept_at_press);
            assert_eq!(stated, want, "{preset:?} {ring:?}");
        }
        if let Some(line) = on(theme.expander.header(none)) {
            let stated = (line.returns_with_window, line.kept_at_press);
            assert_eq!(stated, (None, None), "{preset:?}");
        }
    }
}

/// What a press outside an open context menu does: WinUI uses up the left one and lets the right
/// one through (windows-rows.md W-148), the other desktops use up both (kde-more.md K705,
/// gnome-rows.md GN-84.8, macos.md E16).
#[test]
fn a_right_press_goes_through_winui_s_menu() {
    for (preset, theme) in every_theme() {
        let want = match preset {
            Preset::Windows11 => Some(ContextMenuDismissal::LeftPressConsumed),
            Preset::KdeBreeze | Preset::Adwaita => Some(ContextMenuDismissal::OutsidePressConsumed),
            _ if MACOS.contains(&preset) => Some(ContextMenuDismissal::OutsidePressConsumed),
            _ => None,
        };
        assert_eq!(theme.layout.context_menu_dismissal, want, "{preset:?}");
    }
}

/// A macOS menu stays a moment after a click on one of its items (macos-rows.md MAC-60.32).
#[test]
fn macos_menus_linger() {
    stated_by_macos([118, 116, 125], |theme| theme.timings.menu_linger_ms);
}

/// A tool button of macOS 15 that shows a title has a line at rest, which one with an image alone
/// has not (macos-rows.md MAC-54.2, MAC-17.2); hovered, held and checked the whole body is filled.
#[test]
fn montereys_titled_tool_button_has_a_line() {
    for (preset, theme) in every_theme() {
        let toolbar = &theme.toolbar;
        if preset != Preset::MacosMonterey {
            assert_eq!(toolbar.text_button_stroke, None, "{preset:?}");
            continue;
        }
        let grey = if theme.context.scheme == Scheme::Dark {
            0x41
        } else {
            0xdf
        };
        let line = Stroke::uniform(1.0, Color::from_srgb8(grey, grey, grey, 0xff));
        assert_eq!(toolbar.text_button_stroke, Some(line));
        let stroke = PartStated::STROKE;
        for state in [WidgetState::NONE, WidgetState::DISABLED] {
            assert!(!toolbar.button(state).stated.contains(stroke), "{state:?}");
        }
        for state in [
            WidgetState::HOVER,
            WidgetState::PRESSED,
            WidgetState::CHECKED,
        ] {
            let button = toolbar.button(state);
            assert!(button.stated.contains(stroke), "{state:?}");
            assert_eq!(button.stroke, Stroke::None, "{state:?}");
        }
    }
}

/// In a table of macOS with stripes and grid lines the chosen row is square and as wide as the
/// table (macos-rows.md MAC-60.58), where its highlight is else drawn 10 in and round.
#[test]
fn macos_squares_a_chosen_row_among_stripes() {
    stated_by_macos([true; 3], |theme| theme.list.striped_highlight_fills_row);
}

/// The title of a box stands on top of its frame on macOS, 12 on macOS 15 and 11 on macOS 26 and 27
/// from the frame's leading side, its line, 14 high, down to the frame and on 26 and 27 over its
/// first 2 (macos-rows.md MAC-CTL-13.1, 13.2, MAC-61.2); the others' stand inside.
#[test]
fn macos_titles_stand_over_the_frame() {
    for (preset, theme) in every_theme() {
        let want = match preset {
            Preset::MacosMonterey => Some(Edges::new(0.0, 12.0, 0.0, 12.0)),
            Preset::MacosTahoe | Preset::MacosGoldenGate => Some(Edges::new(0.0, 11.0, -2.0, 11.0)),
            _ => None,
        };
        let group_box = &theme.group_box;
        let above = want.map(|_| TitlePlacement::Above);
        assert_eq!(group_box.title_placement, above, "{preset:?}");
        if want.is_some() {
            assert_eq!(group_box.title_padding, want, "{preset:?}");
            assert_eq!(group_box.title_align, Some(TitleAlign::Start));
            assert_eq!(group_box.title(WidgetState::NONE).size_px, 11.0);
        }
    }
}

/// An overlay scroll bar of GNOME comes and goes on a cubic ease-out of 1000 ms, whole to 8 bits
/// after the 870 that gnome-rows.md GN-84.19 reads; WinUI's is there at once and goes in 123, with
/// the animations off too (windows-rows.md W-99), and macOS' in 250 (macos-rows.md MAC-64.10,
/// MAC-65.34, MAC-67.12).
#[test]
fn adwaitas_bar_fades_in_and_out() {
    let adwaita = Transition {
        duration_ms: 1000,
        delay_ms: 0,
        timing: Timing::CubicBezier(1.0 / 3.0, 1.0, 2.0 / 3.0, 1.0),
    };
    for (after_ms, opacity) in [(16.7, 0.049), (500.0, 0.875), (867.0, 0.9976)] {
        let drawn = adwaita.timing.eased(after_ms / 1000.0, 1000.0);
        assert!(
            drawn.is_some_and(|drawn| (drawn - opacity).abs() < 1e-3),
            "{after_ms}: {drawn:?}"
        );
    }
    let windows = Transition {
        duration_ms: 123,
        delay_ms: 0,
        timing: Timing::Linear,
    };
    let macos = Transition {
        duration_ms: 250,
        delay_ms: 0,
        timing: Timing::CubicBezier(0.42, 0.0, 0.58, 1.0),
    };
    let at_once = Transition {
        duration_ms: 0,
        delay_ms: 0,
        timing: Timing::Linear,
    };
    for (preset, theme) in every_theme() {
        let bar = &theme.scrollbar;
        let want = match preset {
            Preset::Adwaita => [Some(adwaita); 2],
            Preset::Windows11 => [None, Some(windows)],
            _ if MACOS.contains(&preset) => [Some(at_once), Some(macos)],
            _ => [None; 2],
        };
        let stated = [bar.reveal_transition, bar.hide_transition];
        assert_eq!(stated, want, "{preset:?}");
    }
    // `Reduced` runs as `Full` on GNOME and leaves WinUI's fade; an application's own wish for no
    // motion ends both.
    let reduced = ThemeContext::light().with_motion(MotionPreference::Reduced);
    let winui = Theme::preset(Preset::Windows11).resolve(&reduced).scrollbar;
    assert_eq!(winui.hide_transition, Some(windows));
    let none = ThemeContext::light().with_motion(MotionPreference::None);
    for (motion, duration_ms) in [(&reduced, 1000), (&none, 0)] {
        let gnome = Theme::preset(Preset::Adwaita).resolve(motion).scrollbar;
        for transition in [gnome.reveal_transition, gnome.hide_transition] {
            assert_eq!(transition.map(|t| t.duration_ms), Some(duration_ms));
        }
    }
    let winui = Theme::preset(Preset::Windows11).resolve(&none).scrollbar;
    assert_eq!(winui.hide_transition.map(|t| t.duration_ms), Some(0));
}

/// The line above an alert's buttons has a shade over it on GNOME, 4 high (gnome-rows.md GN-92.11);
/// the lines of the other platforms' dialogs have none.
#[test]
fn adwaitas_alert_line_has_a_shade() {
    for (preset, theme) in every_theme() {
        let adwaita = preset == Preset::Adwaita;
        let dialog = &theme.dialog;
        assert_eq!(dialog.area_line_shade, adwaita.then_some(4.0), "{preset:?}");
        assert!(!adwaita || dialog.area_line.is_some());
    }
}

/// The busy bar of macOS rests at each end, its fill as long as an empty bar's (macos-rows.md
/// MAC-49.1, MAC-CTL-9.4).
#[test]
fn macos_busy_bars_rest_at_their_ends() {
    stated_by_macos([175, 122, 122], |theme| {
        theme.progress_bar.indeterminate_rest_ms
    });
    for (preset, theme) in every_theme() {
        if !MACOS.contains(&preset) {
            continue;
        }
        let bar = &theme.progress_bar;
        let spans = bar.indeterminate_spans(std::time::Duration::ZERO);
        assert_eq!(spans, Some(vec![[0.0, 0.0]]), "{preset:?}");
        let fill = bar.fill(WidgetState::INDETERMINATE);
        assert!(
            fill.min_size[0].is_some_and(|least| least > 0.0),
            "{preset:?}"
        );
    }
}

/// The dimming behind a macOS sheet takes longer to come than the sheet's own opacity, 133 ms
/// (macos-rows.md MAC-60.37); under Reduce Motion it is there at once (MAC-28.1).
#[test]
fn macos_sheets_dim_by_their_own_time() {
    let linear = |duration_ms| Transition {
        duration_ms,
        delay_ms: 0,
        timing: Timing::Linear,
    };
    stated_by_macos([241, 271, 251].map(linear), |theme| {
        theme.dialog.scrim_transition
    });
    for preset in MACOS {
        let reduced = ThemeContext::light().with_motion(MotionPreference::Reduced);
        assert_eq!(
            Theme::preset(preset)
                .resolve(&reduced)
                .dialog
                .scrim_transition,
            Some(linear(0)),
            "{preset:?}"
        );
    }
}

/// WinUI's menus slide out of their opening edge and its drop-downs' lists grow under a clip, and
/// shrink as they close (windows.md E73, E75), at once with the animations off (E101); a panel's
/// fade in stays none. No other preset states an unrolling.
#[test]
fn winui_panels_unroll() {
    let unrolls = |theme: &ResolvedTheme| {
        [
            theme.menu.unroll,
            theme.menu.submenu_unroll,
            theme.combo_box.list_unroll,
            theme.combo_box.list_exit_unroll,
        ]
    };
    let want = |ms: [u32; 4]| {
        let panels = [(0.5, true), (0.67, true), (0.5, false), (0.85, false)];
        let mut all = [None; 4];
        for ((one, (hidden, content_moves)), duration_ms) in all.iter_mut().zip(panels).zip(ms) {
            let transition = Transition {
                duration_ms,
                delay_ms: 0,
                timing: Timing::CubicBezier(0.0, 0.0, 0.0, 1.0),
            };
            *one = Some(PanelUnroll::new(hidden, content_moves, transition));
        }
        all
    };
    for (preset, theme) in every_theme() {
        let windows = preset == Preset::Windows11;
        let want = if windows {
            want([250, 250, 250, 167])
        } else {
            [None; 4]
        };
        assert_eq!(unrolls(&theme), want, "{preset:?}");
        if windows {
            let fades = [
                theme.menu.panel(WidgetState::NONE),
                theme.combo_box.list(WidgetState::NONE),
            ];
            assert_eq!(
                fades.map(|part| part.transition.map(|t| t.duration_ms)),
                [Some(0); 2]
            );
        }
    }
    let reduced = ThemeContext::light().with_motion(MotionPreference::Reduced);
    let theme = Theme::preset(Preset::Windows11).resolve(&reduced);
    assert_eq!(unrolls(&theme), want([0; 4]));
}

/// The model held nothing of a tree, so an application drew its arrow and chose its indentation:
/// KDE's 20 a level, 6 to the text and 5 to an icon, its arrow apart from the row (kde-more.md
/// K1305, K1308); GNOME's 20 and 4, at the release (gnome-rows.md GN-95.1, GN-95.6); WinUI's 16,
/// the text right after a box of 40 (windows.md E150, E153); macOS' 13 and 5 (macos-rows.md
/// MAC-60.70), at the release and the highlight under the arrow too (MAC-63.13, MAC-63.14,
/// MAC-65.50, MAC-65.51);
/// the phones state none. Right to left the closed arrow points to the
/// left on KDE and GNOME (kde-more.md K1310, gnome-rows.md GN-95.3) and to the right as before on
/// Windows (windows-rows.md W-152); on macOS its direction was not read.
#[test]
fn each_desktop_states_its_tree() {
    for (preset, theme) in every_theme() {
        let tree = &theme.tree;
        let mirrored = match preset {
            Preset::KdeBreeze | Preset::Adwaita => Some(true),
            Preset::Windows11 => Some(false),
            _ => None,
        };
        assert_eq!(tree.arrow_mirrored, mirrored, "{preset:?}");
        let sizes = [tree.indent, tree.arrow_gap, tree.arrow_icon_gap];
        let ways = [tree.toggles_at_press, tree.highlight_after_arrow];
        let arrow = tree.arrow(WidgetState::NONE);
        let button = tree.arrow_button(WidgetState::NONE);
        let (want, want_ways, size, room, inset) = match preset {
            Preset::KdeBreeze => (
                [Some(20.0), Some(6.0), Some(5.0)],
                [Some(true); 2],
                10.0,
                [Some(20.0), None],
                0.0,
            ),
            Preset::Adwaita => (
                [Some(20.0), Some(4.0), None],
                [Some(false); 2],
                16.0,
                [Some(16.0), Some(theme.typography.body.line_height)],
                0.0,
            ),
            Preset::Windows11 => (
                [Some(16.0), Some(0.0), None],
                [Some(true), Some(false)],
                8.0,
                [Some(40.0), Some(20.0)],
                4.0,
            ),
            _ if MACOS.contains(&preset) => (
                [Some(13.0), Some(5.0), None],
                [Some(false); 2],
                8.15,
                [None; 2],
                14.0,
            ),
            _ => {
                assert_eq!(sizes, [None; 3], "{preset:?}");
                assert_eq!(ways, [None; 2], "{preset:?}");
                assert!(arrow.stated.is_empty() && button.stated.is_empty());
                continue;
            }
        };
        assert_eq!(sizes, want, "{preset:?}");
        assert_eq!(ways, want_ways, "{preset:?}");
        assert_eq!(arrow.size, size, "{preset:?}");
        assert_eq!(button.min_size, room, "{preset:?}");
        assert_eq!(
            button.margin,
            Edges::new(0.0, 0.0, 0.0, inset),
            "{preset:?}"
        );
        let lines = preset == Preset::KdeBreeze;
        assert_eq!(tree.branch_line.is_some(), lines, "{preset:?}");
        assert_eq!(tree.branch_line_disabled.is_some(), lines, "{preset:?}");
        let room = lines.then_some(12.0);
        assert_eq!(tree.branch_line_arrow_room, room, "{preset:?}");
    }
}

/// The height of a side bar section's heading, the room above it and its text's distance from the
/// side: KDE's text, 18 high, stands 12 from the top and 4 from the bottom of 34 (kde-more.md
/// K1298), Windows' in the middle of 40 (windows-rows.md W-66), macOS' in 19 (macos-rows.md
/// MAC-61.10); no other preset has a row.
#[test]
fn a_side_bar_s_heading_has_its_place() {
    for (preset, theme) in every_theme() {
        let sidebar = &theme.sidebar;
        let want = match preset {
            Preset::KdeBreeze => {
                let text = sidebar.section_header(WidgetState::NONE).line_height;
                assert_eq!((26.0 - text) / 2.0, 4.0);
                [Some(26.0), Some(8.0), Some(10.0)]
            }
            Preset::Windows11 => [Some(40.0), None, Some(16.0)],
            _ if MACOS.contains(&preset) => [Some(19.0), Some(13.0), Some(16.0)],
            _ => [None; 3],
        };
        let place = [
            sidebar.section_header_height,
            sidebar.section_header_room_above,
            sidebar.section_header_inset,
        ];
        assert_eq!(place, want, "{preset:?}");
    }
}

/// The first level's arrow stands from the other side of the row right to left, on Windows 4
/// (windows.md E150, E155) and on macOS 14.
#[test]
fn a_tree_s_first_arrow_is_mirrored() {
    let inset = |preset| {
        let rtl = ThemeContext::light().with_direction(Direction::Rtl);
        let theme = Theme::preset(preset).resolve(&rtl);
        theme.tree.arrow_button(WidgetState::NONE).margin
    };
    let from_the_right = |inset| Edges::new(0.0, inset, 0.0, 0.0);
    assert_eq!(inset(Preset::Windows11), from_the_right(4.0));
    for preset in MACOS {
        assert_eq!(inset(preset), from_the_right(14.0), "{preset:?}");
    }
}

/// The rows of a tree slide on KDE, 250 ms at the factors 1 and 2 and at once at 0 (kde-more.md
/// K1309; 0.5 is derived from them), and on macOS, 200 ms (macos-rows.md MAC-63.15, MAC-65.52), and
/// come at once on GNOME and Windows (gnome-rows.md GN-95.7, windows.md E154).
#[test]
fn a_tree_s_rows_slide_on_kde_and_macos() {
    for (preset, theme) in every_theme() {
        let want = match preset {
            Preset::KdeBreeze => Some((250, Timing::QuadInOut)),
            _ if MACOS.contains(&preset) => Some((200, Timing::CubicBezier(0.0, 0.0, 0.58, 1.0))),
            Preset::Adwaita | Preset::Windows11 => Some((0, Timing::Linear)),
            _ => None,
        };
        let slide = theme.tree.rows_transition;
        assert_eq!(slide.map(|t| (t.duration_ms, t.timing)), want, "{preset:?}");
    }
    for (scale, want) in [(0.5, 250), (2.0, 250), (0.0, 0)] {
        let theme = Theme::preset(Preset::KdeBreeze)
            .with_system_overrides(SystemOverrides {
                animation_scale: Some(scale),
                ..SystemOverrides::default()
            })
            .resolve(&ThemeContext::light());
        let slide = theme.tree.rows_transition.map(|t| t.duration_ms);
        assert_eq!(slide, Some(want), "{scale}");
    }
}

/// A tree's arrow by its states: Breeze's alone has a look of its own under the pointer
/// (kde-more.md K1306), GNOME's and WinUI's are the row's text (gnome-rows.md GN-95.3, windows.md
/// E151); disabled each is paler. A branch line is Base and a quarter of Text (K1307).
#[test]
fn a_tree_s_arrow_has_each_desktop_s_colours() {
    let grey = |[r, g, b]: [u8; 3]| Color::from_srgb8(r, g, b, 0xff);
    let black = |alpha| Color::from_srgb8(0, 0, 0, alpha);
    let light = |preset| Theme::preset(preset).resolve(&ThemeContext::light());
    let arrow = |theme: &ResolvedTheme| {
        [
            WidgetState::NONE,
            WidgetState::HOVER,
            WidgetState::PRESSED,
            WidgetState::SELECTED,
            WidgetState::DISABLED,
        ]
        .map(|state| theme.tree.arrow(state).color)
    };
    let kde = light(Preset::KdeBreeze);
    let rest = grey([0x44, 0x47, 0x49]);
    assert_eq!(
        arrow(&kde),
        [
            rest,
            grey([0x3d, 0xae, 0xe9]),
            rest,
            rest,
            grey([0xb5, 0xb6, 0xb7]),
        ]
    );
    assert_eq!(
        (kde.tree.branch_line, kde.tree.branch_line_disabled),
        (
            Some(Stroke::uniform(1.0, grey([0xc8, 0xc9, 0xca]))),
            Some(Stroke::uniform(1.0, grey([0xe1; 3]))),
        )
    );
    let windows = light(Preset::Windows11);
    let [text, pressed, disabled] = [0xe4, 0x9e, 0x5c].map(black);
    assert_eq!(arrow(&windows), [text, text, pressed, text, disabled]);
    for (state, color) in [
        (WidgetState::NONE, text),
        (WidgetState::PRESSED, pressed),
        (WidgetState::DISABLED, disabled),
    ] {
        assert_eq!(windows.tree.item_label(state).color, color, "{state:?}");
    }
    let gnome = light(Preset::Adwaita);
    let text = gnome.typography.body.color;
    let [rest, hover, pressed, selected, disabled] = arrow(&gnome);
    assert_eq!([rest, hover, pressed, selected], [text; 4]);
    assert_eq!(disabled, text.mul_alpha(0.5));
}

/// A tree's arrow under each desktop's raised contrast, in both schemes: macOS' darker and lighter
/// than its secondary label (macos-rows.md MAC-60.71), GNOME's disabled at 0.4 in place of 0.5
/// (gnome-rows.md GN-95.3). Without them the arrow stayed as it is at the normal contrast.
#[test]
fn a_tree_s_arrow_follows_the_contrast() {
    let arrow = |preset, ctx: &ThemeContext, contrast, state| {
        let theme = Theme::preset(preset).resolve(&ctx.clone().with_contrast(contrast));
        assert_eq!(theme.context.contrast, contrast, "{preset:?}");
        theme.tree.arrow(state).color
    };
    let schemes = [ThemeContext::light(), ThemeContext::dark()];
    for (ctx, grey) in schemes.iter().zip([0x6c, 0x8b]) {
        let want = Color::from_srgb8(grey, grey, grey, 0xff);
        for preset in MACOS {
            let raised = arrow(preset, ctx, Contrast::Increased, WidgetState::NONE);
            assert_eq!(raised, want, "{preset:?}");
            let normal = arrow(preset, ctx, Contrast::Normal, WidgetState::NONE);
            assert_ne!(normal, want, "{preset:?}");
        }
    }
    let texts = [[0x00, 0x00, 0x06, 0xcc], [0xff; 4]];
    for (ctx, (text, faded)) in schemes.iter().zip(texts.into_iter().zip([0x52, 0x66])) {
        let [r, g, b, a] = text;
        let high = |state| arrow(Preset::Adwaita, ctx, Contrast::High, state);
        for state in [
            WidgetState::NONE,
            WidgetState::HOVER,
            WidgetState::PRESSED,
            WidgetState::SELECTED,
        ] {
            assert_eq!(high(state), Color::from_srgb8(r, g, b, a), "{state:?}");
        }
        let disabled = high(WidgetState::DISABLED);
        assert_eq!(disabled, Color::from_srgb8(r, g, b, faded));
    }
}

/// A tree's row is as high as a list's but on Windows, 32 for the list's 40, its text 1 over the
/// middle (windows.md E150).
#[test]
fn windows_tree_rows_are_lower_than_a_list_s() {
    for (preset, theme) in every_theme() {
        let row = theme.tree.row(WidgetState::NONE);
        if preset == Preset::Windows11 {
            assert_eq!(row.min_size, [None, Some(32.0)]);
            assert_eq!((row.padding.top, row.padding.bottom), (5.0, 7.0));
        } else {
            assert_eq!(row, PartStyle::default(), "{preset:?}");
        }
    }
}

/// WinUI draws the check mark along its line in a time of its own (windows.md E146), at once with
/// the animations off; Breeze draws it by the box's fade (kde-more.md K178), and the other presets
/// draw none along.
#[test]
fn winui_draws_its_check_along() {
    let reveal = |theme: &ResolvedTheme| {
        let checkbox = &theme.checkbox;
        (checkbox.check_reveal, checkbox.check_reveal_transition)
    };
    let drawn = |duration_ms| {
        let transition = Transition {
            duration_ms,
            delay_ms: 0,
            timing: Timing::CubicBezier(0.55, 0.0, 0.0, 1.0),
        };
        (Some(MarkReveal::DrawnAlong), Some(transition))
    };
    for (preset, theme) in every_theme() {
        let want = match preset {
            Preset::Windows11 => drawn(317),
            Preset::KdeBreeze => (Some(MarkReveal::DrawnAlong), None),
            _ => (None, None),
        };
        assert_eq!(reveal(&theme), want, "{preset:?}");
    }
    let reduced = ThemeContext::light().with_motion(MotionPreference::Reduced);
    let theme = Theme::preset(Preset::Windows11).resolve(&reduced);
    assert_eq!(reveal(&theme), drawn(0));
}

/// Tab reaches macOS' controls with Full Keyboard Access on alone (macos-rows.md F2F-1.1, F2F-1.2),
/// as it does the tool bar's buttons; off and not read are the same. Without the system's answer
/// laid over it every button stayed a Tab stop.
#[test]
fn full_keyboard_access_gives_macos_controls_the_tab() {
    for preset in MACOS {
        for (access, want) in [(Some(true), true), (Some(false), false), (None, false)] {
            let system = SystemOverrides {
                full_keyboard_access: access,
                ..SystemOverrides::default()
            };
            let theme = Theme::preset(preset)
                .with_system_overrides(system)
                .resolve(&ThemeContext::light());
            assert_eq!(theme.button.takes_tab, Some(want), "{preset:?} {access:?}");
        }
    }
}
