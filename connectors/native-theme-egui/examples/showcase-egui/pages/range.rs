//! Range (spec §10.4's palette table): `Role::Slider`, `Role::ProgressBar`, `Role::Spinner`,
//! egui's own widgets (the range slider among them) and the companion crate's slider and range
//! slider, with tick marks, progress bar and spinner.

use native_theme_egui::{Role, RoleVariant, ThemeAtlas};
use native_theme_egui_widgets::progress_bar::ProgressBar;
use native_theme_egui_widgets::slider::{RangeSlider, Slider, TickSide};
use native_theme_egui_widgets::spinner::Spinner;

use super::{DemoState, caption};
use crate::demo::{self, Registry};

/// The values the sliders with tick marks mark: demo data, a mark at each quarter of the range.
const TICKS: [f64; 5] = [0.0, 25.0, 50.0, 75.0, 100.0];

pub(crate) fn show(
    reg: &mut Registry,
    state: &mut DemoState,
    _atlas: &ThemeAtlas,
    ui: &mut egui::Ui,
) {
    let normal = RoleVariant::Normal;
    let range = 0.0..=100.0;

    caption(reg, ui, "Slider (Role::Slider)");
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            demo::scoped(reg, ui, Role::Slider, normal, "Slider (horizontal)", |ui| {
                ui.add(egui::Slider::new(&mut state.slider, range.clone()).show_value(false))
                    .accessible_name("Slider (horizontal)")
            });
            demo::scoped(
                reg,
                ui,
                Role::Slider,
                normal,
                "Slider (with its value)",
                |ui| ui.add(egui::Slider::new(&mut state.slider, range.clone()).text("value")),
            );
            demo::scoped(
                reg,
                ui,
                Role::Slider,
                normal,
                "Slider (trailing fill)",
                |ui| {
                    ui.add(egui::Slider::new(&mut state.slider, range.clone()).trailing_fill(true))
                        .accessible_name("Slider (trailing fill)")
                },
            );
            let mut disabled = state.slider;
            demo::scoped(
                reg,
                ui,
                Role::Slider,
                RoleVariant::Disabled,
                "Slider (disabled)",
                |ui| {
                    ui.add_enabled(false, egui::Slider::new(&mut disabled, range.clone()))
                        .accessible_name("Slider (disabled)")
                },
            );
            // The companion crate's slider (docs/archive/todo_egui-widgets-spec.md §4.2): its knob in
            // `slider.thumb(NONE).fill`, where egui's resting knob takes the rail's colour.
            demo::widget(
                reg,
                ui,
                Role::Slider,
                normal,
                "Slider (native-theme-egui-widgets)",
                |ui| {
                    ui.add(Slider::new(&mut state.slider, range.clone()))
                        .accessible_name("Slider (native-theme-egui-widgets)")
                },
            );
            let mut disabled = state.slider;
            demo::widget(
                reg,
                ui,
                Role::Slider,
                RoleVariant::Disabled,
                "Slider (native-theme-egui-widgets, disabled)",
                |ui| {
                    ui.add(Slider::new(&mut disabled, range.clone()).enabled(false))
                        .accessible_name("Slider (native-theme-egui-widgets, disabled)")
                },
            );
            // The theme's tick marks, which egui's slider does not draw (the 0.8.3 spec's E6):
            // `slider.tick_length` long at each value, `slider.tick`'s margin from the rail, the
            // marks up to the value in `slider.tick(CHECKED).fill` and the others in
            // `slider.tick(NONE).fill`.
            demo::widget(
                reg,
                ui,
                Role::Slider,
                normal,
                "Slider (native-theme-egui-widgets, tick marks)",
                |ui| {
                    ui.add(
                        Slider::new(&mut state.slider, range.clone()).ticks(TICKS, TickSide::Below),
                    )
                    .accessible_name("Slider (native-theme-egui-widgets, tick marks)")
                },
            );
        });
        // The companion crate's vertical slider: K130's slider turned, its lowest value at the
        // bottom, the marks left and right of the rail at `slider.tick`'s margin for
        // `orientation=Vertical`.
        demo::widget(reg, ui, Role::Slider, normal, "Slider (vertical)", |ui| {
            ui.add(
                Slider::new(&mut state.vertical, range.clone())
                    .vertical()
                    .ticks(TICKS, TickSide::Both),
            )
            .accessible_name("Slider (vertical)")
        });
    });

    // egui's range slider, in the slider's scope: the rail in `widgets.inactive`'s fill and
    // radius, the fill between the handles in `selection.bg_fill`, and each handle in its own
    // state's `bg_fill`, `fg_stroke` and `expansion`, painted as the slider paints its one
    // (`egui-0.37.0/src/widgets/slider_core.rs`, `paint_rail`, `paint_fill`, `paint_handle`).
    caption(reg, ui, "RangeSlider (Role::Slider)");
    demo::scoped(reg, ui, Role::Slider, normal, "RangeSlider", |ui| {
        ui.add(
            egui::RangeSlider::new(&mut state.range_low, &mut state.range_high, range.clone())
                .text("range"),
        )
    });
    reg.note_last(
        "the resting handles",
        "in the rail's colour, slider.track(NONE).fill: egui paints a handle in its state's \
         fill, and the resting state's is the rail's (egui 0.37.0 src/widgets/slider_core.rs, \
         paint_rail and paint_handle); a hovered handle takes slider.thumb(HOVER).fill and a \
         focused or dragged one slider.thumb(PRESSED).fill (src/widgets/range_slider.rs), each \
         one the theme leaves unstated egui's own where egui's own changes from rest in that \
         state, else slider.thumb(NONE).fill where stated (style::derived::slider_thumb_colours)",
    );

    // The companion crate's range slider (the 0.8.3 spec's E6): each knob in
    // `slider.thumb`'s fill and outline for its own state, a focus stop and a `Slider` node of its
    // own, the fill between them in `slider.active_track`'s, and the theme's tick marks on both
    // sides, those between the knobs in `slider.tick(CHECKED).fill`.
    demo::widget(
        reg,
        ui,
        Role::Slider,
        normal,
        "RangeSlider (native-theme-egui-widgets, tick marks)",
        |ui| {
            ui.add(
                RangeSlider::new(&mut state.range_low, &mut state.range_high, range.clone())
                    .ticks(TICKS, TickSide::Both),
            )
            .accessible_name("RangeSlider (native-theme-egui-widgets, tick marks)")
        },
    );
    let (mut low, mut high) = (state.range_low, state.range_high);
    demo::widget(
        reg,
        ui,
        Role::Slider,
        RoleVariant::Disabled,
        "RangeSlider (native-theme-egui-widgets, disabled)",
        |ui| {
            ui.add(
                RangeSlider::new(&mut low, &mut high, range.clone())
                    .enabled(false)
                    .ticks(TICKS, TickSide::Below),
            )
            .accessible_name("RangeSlider (native-theme-egui-widgets, disabled)")
        },
    );

    caption(reg, ui, "ProgressBar (Role::ProgressBar)");
    // The percentage beside the bar, as the platforms draw it: egui's `show_percentage` paints
    // it inside the bar, which the theme's track height (spec §5.5) is too thin for.
    demo::scoped_container(
        reg,
        ui,
        Role::ProgressBar,
        normal,
        "ProgressBar with its percentage",
        |ui, seam, reg| {
            // One row: `ui.horizontal` bounds the height a right-to-left layout would otherwise
            // take from the whole page.
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    seam.add(reg, ui, "ProgressBar percentage", |ui| {
                        ui.label(format!("{:.0}%", state.progress * 100.0))
                    });
                    seam.add(reg, ui, "ProgressBar (with its percentage)", |ui| {
                        ui.add(egui::ProgressBar::new(state.progress))
                    });
                });
            })
            .response
        },
    );
    demo::scoped(
        reg,
        ui,
        Role::ProgressBar,
        normal,
        "ProgressBar (animated)",
        |ui| ui.add(egui::ProgressBar::new(state.progress).animate(true)),
    );
    // The companion crate's bar (docs/archive/todo_egui-widgets-spec.md §4.9), animated: egui's
    // busy animation under the stated corner radius, still under reduced motion.
    demo::widget(
        reg,
        ui,
        Role::ProgressBar,
        normal,
        "ProgressBar (native-theme-egui-widgets, animated)",
        |ui| ui.add(ProgressBar::new(state.progress).animate(true)),
    );
    // Its percentage beside the groove in the bar's own length, where the theme states its place
    // (kde-breeze, K237); elsewhere egui's own text over the bar, asked for only where the bar is
    // as high as the text.
    let beside = demo::value(ui, |r| r.progress_bar.label_gap)
        .flatten()
        .is_some();
    let shown = beside
        || demo::measured(ui, Role::ProgressBar, normal, |ui| {
            ui.spacing().interact_size.y >= ui.text_style_height(&egui::TextStyle::Button)
        });
    demo::widget(
        reg,
        ui,
        Role::ProgressBar,
        normal,
        "ProgressBar (native-theme-egui-widgets, with its percentage)",
        |ui| {
            let bar = ProgressBar::new(state.progress);
            ui.add(if shown { bar.show_percentage() } else { bar })
        },
    );
    if !shown {
        reg.note_last(
            "show_percentage",
            "not asked for: the theme states no place beside the groove for the text \
             (progress_bar.label_gap), so it would lie over the bar, which is lower than the text",
        );
    }
    // The companion crate's busy bar (the 0.8.3 spec's E21): the theme's stripes over the whole
    // bar, moving in the reading direction, still under reduced motion; egui's own pulse
    // over the whole bar where the theme states no stripes.
    demo::widget(
        reg,
        ui,
        Role::ProgressBar,
        normal,
        "ProgressBar (native-theme-egui-widgets, busy)",
        |ui| ui.add(ProgressBar::busy()),
    );
    // Disabled, both kinds of stripes in the theme's disabled colours.
    demo::widget(
        reg,
        ui,
        Role::ProgressBar,
        RoleVariant::Disabled,
        "ProgressBar (native-theme-egui-widgets, busy, disabled)",
        |ui| ui.add_enabled(false, ProgressBar::busy()),
    );

    caption(reg, ui, "Spinner (Role::Spinner)");
    ui.horizontal(|ui| {
        demo::scoped(reg, ui, Role::Spinner, normal, "Spinner", |ui| {
            ui.add(egui::Spinner::new())
        });
        demo::scoped(reg, ui, Role::Spinner, normal, "ui.spinner", |ui| {
            ui.spinner()
        });
        // The companion crate's spinner: the icon set's busy icon, turned, where `spinner.kind` is
        // an icon, its indicator, or an arc at `spinner.stroke_width`.
        demo::widget(
            reg,
            ui,
            Role::Spinner,
            normal,
            "Spinner (native-theme-egui-widgets)",
            |ui| ui.add(Spinner::new()),
        );
        // Disabled, in `spinner.disabled_color` where the theme states one.
        demo::widget(
            reg,
            ui,
            Role::Spinner,
            RoleVariant::Disabled,
            "Spinner (native-theme-egui-widgets, disabled)",
            |ui| ui.add_enabled(false, Spinner::new()),
        );
    });
}
