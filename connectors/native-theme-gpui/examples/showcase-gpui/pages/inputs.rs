//! The Inputs page.

use gpui::{
    Axis, Context, IntoElement, ParentElement, SharedString, Styled, Window, prelude::*, px,
};
use gpui_component::{IconName, v_flex};

use crate::app::Showcase;
use crate::demo::{self, InputField, InputGroupStates, WaveformKind, inputs_kit, questionnaire};
use crate::pages::page_root;
use crate::support::{NativeStyled as _, h_row, metric, with_gap};
use crate::{
    INPUTS_CHECKBOX_AUTOSAVE, INPUTS_CHECKBOX_NOTIFICATIONS, INPUTS_FIELD,
    INPUTS_FIELD_HEIGHT_ONLY, INPUTS_LIST_INPUT, INPUTS_SELECT_HIGHLIGHT, INPUTS_SPEECH_BUTTON,
    INPUTS_SPELLING_INPUT, INPUTS_TEXTAREA, INPUTS_TOKEN_LABEL, PROBE_RATING, probe,
};

impl Showcase {
    // -----------------------------------------------------------------------
    // Page: Inputs
    // -----------------------------------------------------------------------
    pub(crate) fn render_inputs_page(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + InteractiveElement {
        let ui = &self.info_ui;
        let widget_gap = metric(cx, native_theme_gpui::geometry::widget_gap);
        let on_checkbox_a = cx.listener(|this, val: &bool, _w, cx| {
            this.checkbox_a = *val;
            cx.notify();
        });
        let on_checkbox_b = cx.listener(|this, val: &bool, _w, cx| {
            this.checkbox_b = *val;
            cx.notify();
        });
        let on_radio = cx.listener(|this, ix: &usize, _w, cx| {
            this.radio_index = Some(*ix);
            cx.notify();
        });
        let on_switch = cx.listener(|this, val: &bool, _w, cx| {
            this.switch_on = *val;
            cx.notify();
        });
        let on_rating = cx.listener(|this, value: &usize, _w, cx| {
            this.rating_value = *value;
            cx.notify();
        });
        let speech_capturing = self.speech_state.read(cx).status().is_capturing();
        let speech_label = if speech_capturing { "Stop" } else { "Listen" };
        let speech_stop_keyboard =
            self.speech_stop_focus.is_focused(window) && window.last_input_was_keyboard();
        let speech_state = self.speech_state.clone();

        page_root(cx)
            .flex_1()
            .child(demo::heading(
                ui,
                cx,
                "inputs-heading-text-input",
                "Text Input",
            ))
            .child(
                with_gap(v_flex(), widget_gap)
                    .child(
                        demo::text_input(
                            ui,
                            cx,
                            INPUTS_FIELD,
                            &self.input_state,
                            InputField::Refined,
                            false,
                            px(360.0),
                        )
                        .self_start_dir(cx),
                    )
                    // The same height rule without the rest of the
                    // refinement: what `geometry::input_height` is for.
                    .child(
                        demo::text_input(
                            ui,
                            cx,
                            INPUTS_FIELD_HEIGHT_ONLY,
                            &self.input_height_state,
                            InputField::HeightOnly,
                            false,
                            px(360.0),
                        )
                        .self_start_dir(cx),
                    ),
            )
            .child(demo::heading(
                ui,
                cx,
                "inputs-heading-textarea",
                "Textarea (multi-line, the same input surface)",
            ))
            .child(
                demo::textarea(
                    ui,
                    cx,
                    INPUTS_TEXTAREA,
                    &self.textarea_demo,
                    px(360.0),
                    px(90.0),
                )
                .self_start_dir(cx),
            )
            .child(demo::heading(
                ui,
                cx,
                "inputs-heading-input-group",
                "InputGroup",
            ))
            .child(
                demo::input_groups(
                    ui,
                    cx,
                    "inputs-input-groups",
                    InputGroupStates {
                        search: &self.input_group_state,
                        copy: &self.input_group_button_state,
                        notes: &self.input_group_textarea_state,
                        search_icon: self.sample_icon(IconName::Search),
                        copy_icon: self.sample_icon(IconName::Copy),
                    },
                    px(360.0),
                    widget_gap,
                )
                .self_start_dir(cx),
            )
            .child(demo::heading(
                ui,
                cx,
                "inputs-heading-number-input",
                "Number Input",
            ))
            .child(
                demo::number_input(
                    ui,
                    cx,
                    "inputs-number-input",
                    "Sample number",
                    demo::NumberStates {
                        input: &self.number_input_state,
                        #[cfg(feature = "widgets")]
                        spin: &self.number_field,
                    },
                    px(200.0),
                    true,
                )
                .self_start_dir(cx),
            )
            .child(demo::heading(
                ui,
                cx,
                "inputs-heading-checkboxes",
                "Checkboxes",
            ))
            .child(
                with_gap(v_flex(), widget_gap)
                    .child(
                        demo::checkbox(
                            ui,
                            cx,
                            INPUTS_CHECKBOX_NOTIFICATIONS,
                            "Enable notifications",
                            self.checkbox_a,
                            Some(on_checkbox_a),
                        )
                        .self_start_dir(cx),
                    )
                    .child(
                        demo::checkbox(
                            ui,
                            cx,
                            INPUTS_CHECKBOX_AUTOSAVE,
                            "Auto-save drafts",
                            self.checkbox_b,
                            Some(on_checkbox_b),
                        )
                        .self_start_dir(cx),
                    )
                    .child(
                        demo::checkbox(
                            ui,
                            cx,
                            "inputs-checkbox-disabled",
                            "Disabled checkbox",
                            self.checkbox_c,
                            None::<fn(&bool, &mut Window, &mut gpui::App)>,
                        )
                        .self_start_dir(cx),
                    )
                    .child(
                        demo::mixed_checkbox(
                            ui,
                            cx,
                            "inputs-checkbox-mixed",
                            "Mixed, gpui-component's",
                            false,
                        )
                        .self_start_dir(cx),
                    )
                    .child(
                        demo::mixed_checkbox(
                            ui,
                            cx,
                            "inputs-checkbox-mixed-theme",
                            demo::mixed_checkbox_label(cx),
                            true,
                        )
                        .self_start_dir(cx),
                    ),
            )
            .child(demo::heading(ui, cx, "inputs-heading-radio", "Radio Group"))
            .child(demo::radio_group(
                ui,
                cx,
                "inputs-radio-group",
                &["Option A", "Option B", "Option C"],
                self.radio_index,
                on_radio,
            ))
            .child(demo::heading(ui, cx, "inputs-heading-switch", "Switch"))
            .child(
                with_gap(h_row(cx), widget_gap)
                    .child(demo::switch(
                        ui,
                        cx,
                        "inputs-switch-feature",
                        "Feature toggle",
                        self.switch_on,
                        Some(on_switch),
                        None,
                    ))
                    .child(demo::switch(
                        ui,
                        cx,
                        "inputs-switch-disabled",
                        "Disabled",
                        true,
                        None::<fn(&bool, &mut Window, &mut gpui::App)>,
                        None,
                    )),
            )
            .child(demo::heading(
                ui,
                cx,
                "inputs-heading-slider",
                format!("Slider (value: {:.0})", self.slider_value),
            ))
            .child(
                demo::slider(
                    ui,
                    cx,
                    "inputs-slider",
                    "Sample value",
                    &self.slider_state,
                    Axis::Horizontal,
                    px(360.0),
                )
                .self_start_dir(cx),
            )
            // A range state's two thumbs, and the vertical axis.
            .child(
                with_gap(h_row(cx), widget_gap)
                    .items_center()
                    .child(demo::slider(
                        ui,
                        cx,
                        "inputs-slider-range",
                        "Sample range",
                        &self.range_slider_state,
                        Axis::Horizontal,
                        px(360.0),
                    ))
                    .child(demo::slider(
                        ui,
                        cx,
                        "inputs-slider-vertical",
                        "Vertical sample value",
                        &self.vertical_slider_state,
                        Axis::Vertical,
                        px(120.0),
                    )),
            )
            .child(
                demo::disabled_slider(
                    ui,
                    cx,
                    "inputs-slider-disabled",
                    "Disabled sample value",
                    &self.disabled_slider_state,
                    px(360.0),
                )
                .self_start_dir(cx),
            )
            .child(demo::heading(
                ui,
                cx,
                "inputs-heading-rating",
                format!("Rating ({} of 5 stars)", self.rating_value),
            ))
            .child(
                with_gap(h_row(cx), widget_gap)
                    .items_center()
                    .child(probe(
                        PROBE_RATING,
                        demo::rating(ui, cx, "inputs-rating", self.rating_value, Some(on_rating)),
                    ))
                    .child(
                        demo::caption(
                            ui,
                            cx,
                            "inputs-rating-value",
                            SharedString::from(format!("value: {}", self.rating_value)),
                        )
                        .self_start(),
                    )
                    .child(demo::rating(
                        ui,
                        cx,
                        "inputs-rating-disabled",
                        2,
                        None::<fn(&usize, &mut Window, &mut gpui::App)>,
                    )),
            )
            .child(demo::heading(
                ui,
                cx,
                "inputs-heading-otp",
                "OTP Input (6 digits)",
            ))
            .child(demo::otp_input(ui, cx, "inputs-otp", &self.otp_state, 2).self_start_dir(cx))
            .child(demo::heading(
                ui,
                cx,
                "inputs-heading-select",
                "Select (the same trigger as a Combobox, with the carried font colour)",
            ))
            .child(
                demo::select(
                    ui,
                    cx,
                    "inputs-select",
                    &self.select_demo,
                    "Pick an icon theme…",
                    px(260.0),
                )
                .self_start_dir(cx),
            )
            .child(demo::heading(
                ui,
                cx,
                "inputs-heading-select-highlight",
                "Select, searchable, highlight_matches(true): type to see the match",
            ))
            .child(
                demo::highlighted_select(
                    ui,
                    cx,
                    INPUTS_SELECT_HIGHLIGHT,
                    &self.highlight_select,
                    "Search the icon themes…",
                    px(260.0),
                )
                .self_start_dir(cx),
            )
            .when_some(self.combo_samples(ui, cx), |page, samples| {
                page.children(samples)
            })
            .child(demo::heading(
                ui,
                cx,
                "inputs-heading-color-picker",
                "ColorPicker",
            ))
            .child(
                demo::color_picker(
                    ui,
                    cx,
                    "inputs-color-picker",
                    &self.color_picker_state,
                    "Pick a color",
                )
                .self_start_dir(cx),
            )
            .child(demo::heading(
                ui,
                cx,
                "inputs-heading-color-select",
                "ColorSelect",
            ))
            .child(
                demo::color_select(ui, cx, "inputs-color-select", &self.color_select_state)
                    .self_start_dir(cx),
            )
            .when_some(self.color_field_sample(ui, cx), |page, samples| {
                page.children(samples)
            })
            .child(demo::heading(
                ui,
                cx,
                "inputs-heading-speech-waveform",
                "SpeechButton, SpeechWaveform & SpeechIndicator",
            ))
            .child(
                with_gap(v_flex(), widget_gap)
                    .child(
                        with_gap(h_row(cx), widget_gap)
                            .items_center()
                            .child(demo::action_button(
                                ui,
                                cx,
                                "inputs-speech-toggle",
                                speech_label,
                                "starts the synthetic input, or stops it",
                                move |_, _, cx| speech_state.update(cx, |s, cx| s.toggle(cx)),
                            ))
                            .child(demo::speech_button(
                                ui,
                                cx,
                                INPUTS_SPEECH_BUTTON,
                                &self.speech_state,
                            ))
                            .child(demo::speech_waveform(
                                ui,
                                cx,
                                "inputs-speech-waveform",
                                &self.speech_state,
                                WaveformKind::Bars,
                            ))
                            .when(speech_capturing, |row| {
                                row.child(demo::speech_indicator(
                                    ui,
                                    cx,
                                    "inputs-speech-indicator",
                                    &self.speech_state,
                                    &self.speech_stop_focus,
                                    speech_stop_keyboard,
                                ))
                            }),
                    )
                    .child(demo::speech_waveform(
                        ui,
                        cx,
                        "inputs-speech-waveform-liquid",
                        &self.speech_state,
                        WaveformKind::Liquid,
                    )),
            )
            .child(demo::heading(
                ui,
                cx,
                "inputs-heading-date-picker",
                "DatePicker",
            ))
            .child(demo::date_picker(
                ui,
                cx,
                "inputs-date-picker",
                &self.date_picker_state,
                "Select a date",
            ))
            .when_some(self.date_field_sample(ui, cx), |page, samples| {
                page.children(samples)
            })
            .child(demo::heading(
                ui,
                cx,
                "inputs-heading-time-field",
                "TimeField",
            ))
            .child(
                demo::time_field(ui, cx, "inputs-time-field", &self.time_field_state)
                    .self_start_dir(cx),
            )
            .child(demo::heading(
                ui,
                cx,
                "inputs-heading-token-input",
                "Input with an inline token",
            ))
            .child(
                demo::token_input(
                    ui,
                    cx,
                    "inputs-token-input",
                    &self.token_input_state,
                    px(360.0),
                )
                .self_start_dir(cx),
            )
            .child(demo::heading(
                ui,
                cx,
                "inputs-heading-token-label",
                "Token outside an input (InputToken::label)",
            ))
            .child(
                demo::token_label(ui, cx, INPUTS_TOKEN_LABEL, "@native-theme").self_start_dir(cx),
            )
            .child(demo::heading(
                ui,
                cx,
                "inputs-heading-list-input",
                "Input with suggestion list (Input::list): type or press Down",
            ))
            .child(
                demo::list_input(
                    ui,
                    cx,
                    INPUTS_LIST_INPUT,
                    &self.list_input_state,
                    &self.list_input_suggestions,
                    px(360.0),
                )
                .self_start_dir(cx),
            )
            .child(demo::heading(
                ui,
                cx,
                "inputs-heading-spelling-input",
                "Input with spell checking (SpellChecker): a fixed word list",
            ))
            .child(
                demo::spelling_input(
                    ui,
                    cx,
                    INPUTS_SPELLING_INPUT,
                    &self.spelling_input_state,
                    px(360.0),
                )
                .self_start_dir(cx),
            )
            .child(demo::heading(ui, cx, "inputs-heading-calendar", "Calendar"))
            .child(
                demo::calendar(ui, cx, "inputs-calendar", &self.calendar_state).self_start_dir(cx),
            )
            .children(self.kit_samples(ui, cx))
            .child(demo::heading(
                ui,
                cx,
                "inputs-heading-questionnaire",
                "Questionnaire: one question at a time",
            ))
            .child(questionnaire::questionnaire(ui, cx, &self.questionnaire).self_start_dir(cx))
    }

    /// The Select and the Combobox whose rows are each as tall as their
    /// text, and the DatePicker of another time zone, with their headings.
    fn kit_samples(
        &self,
        ui: &gpui::Entity<crate::info::InfoRegistry>,
        cx: &Context<Self>,
    ) -> Vec<gpui::AnyElement> {
        let samples = vec![
            demo::heading(
                ui,
                cx,
                "inputs-heading-tall-select",
                "Select, variable_item_height(true): each row as tall as its text",
            )
            .into_any_element(),
            inputs_kit::tall_select(ui, cx, &self.inputs_kit)
                .self_start_dir(cx)
                .into_any_element(),
            demo::heading(
                ui,
                cx,
                "inputs-heading-tall-combobox",
                "Combobox, several choices, variable_item_height(true)",
            )
            .into_any_element(),
            inputs_kit::tall_combobox(ui, cx, &self.inputs_kit)
                .self_start_dir(cx)
                .into_any_element(),
        ];
        #[cfg(feature = "widgets")]
        let samples = samples
            .into_iter()
            .chain([
                demo::heading(
                    ui,
                    cx,
                    "inputs-heading-zoned-date-picker",
                    "DatePicker, time_zone: today is that of UTC+14",
                )
                .into_any_element(),
                inputs_kit::zoned_date_picker(ui, cx, &self.inputs_kit).into_any_element(),
            ])
            .collect();
        samples
    }

    /// The connector's editable combo box and a disabled drop-down, with
    /// their headings; none without the theme-drawn widgets.
    fn combo_samples(
        &self,
        ui: &gpui::Entity<crate::info::InfoRegistry>,
        cx: &Context<Self>,
    ) -> Option<Vec<gpui::AnyElement>> {
        #[cfg(feature = "widgets")]
        {
            Some(vec![
                demo::heading(
                    ui,
                    cx,
                    "inputs-heading-editable-select",
                    "Editable combo box (EditableDropDown): type, or pick a row",
                )
                .into_any_element(),
                demo::editable_select(
                    ui,
                    cx,
                    "inputs-editable-select",
                    &self.editable_select,
                    &self.editable_input,
                    px(260.0),
                )
                .self_start_dir(cx)
                .into_any_element(),
                demo::heading(ui, cx, "inputs-heading-select-disabled", "Select, disabled")
                    .into_any_element(),
                demo::disabled_select(
                    ui,
                    cx,
                    "inputs-select-disabled",
                    &self.disabled_select,
                    px(260.0),
                )
                .self_start_dir(cx)
                .into_any_element(),
            ])
        }
        #[cfg(not(feature = "widgets"))]
        {
            let _ = (ui, cx);
            None
        }
    }

    /// The connector's date field (KDE's `KDateComboBox`) with its heading;
    /// none without the theme-drawn widgets.
    fn date_field_sample(
        &self,
        ui: &gpui::Entity<crate::info::InfoRegistry>,
        cx: &Context<Self>,
    ) -> Option<Vec<gpui::AnyElement>> {
        #[cfg(feature = "widgets")]
        {
            Some(vec![
                demo::heading(
                    ui,
                    cx,
                    "inputs-heading-date-field",
                    "DateField: the platform's date combo box",
                )
                .into_any_element(),
                demo::date_field(
                    ui,
                    cx,
                    "inputs-date-field",
                    &self.date_field_state,
                    px(260.0),
                )
                .self_start_dir(cx)
                .into_any_element(),
            ])
        }
        #[cfg(not(feature = "widgets"))]
        {
            let _ = (ui, cx);
            None
        }
    }

    /// The connector's colour field (KDE's `KColorCombo`) with its heading;
    /// none without the theme-drawn widgets.
    fn color_field_sample(
        &self,
        ui: &gpui::Entity<crate::info::InfoRegistry>,
        cx: &Context<Self>,
    ) -> Option<Vec<gpui::AnyElement>> {
        #[cfg(feature = "widgets")]
        {
            Some(vec![
                demo::heading(
                    ui,
                    cx,
                    "inputs-heading-color-field",
                    "ColorField: a colour from the application's list",
                )
                .into_any_element(),
                demo::color_field(
                    ui,
                    cx,
                    "inputs-color-field",
                    &self.color_field_state,
                    &self.color_picker_state,
                    px(260.0),
                )
                .self_start_dir(cx)
                .into_any_element(),
            ])
        }
        #[cfg(not(feature = "widgets"))]
        {
            let _ = (ui, cx);
            None
        }
    }
}
