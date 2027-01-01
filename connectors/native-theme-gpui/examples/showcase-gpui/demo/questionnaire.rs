//! The Inputs page's `Questionnaire`: questions asked one at a time, a
//! single answer, several answers, and one the user types.

use gpui::{
    App, Context, Div, Entity, Pixels, SharedString, Stateful, Subscription, Window, div,
    prelude::*, px,
};
use gpui_component::{
    ActiveTheme,
    input::InputState,
    questionnaire::{
        Questionnaire, QuestionnaireActions, QuestionnaireChoice, QuestionnaireChoiceDefinition,
        QuestionnaireChoiceDescription, QuestionnaireChoices, QuestionnaireDescription,
        QuestionnaireError, QuestionnaireInput, QuestionnaireInputDefinition, QuestionnaireItem,
        QuestionnaireItemDefinition, QuestionnaireNext, QuestionnairePrevious,
        QuestionnaireProgress, QuestionnaireSchemaError, QuestionnaireShortcutMode,
        QuestionnaireSkip, QuestionnaireState, QuestionnaireSubmit, QuestionnaireTitle,
    },
};

use crate::app::Showcase;
use crate::info::{self, InfoExt, InfoRegistry, native_value};
use crate::support::refined;

/// The id and debug selector of [`questionnaire`]; its choices are tagged
/// `{QUESTIONNAIRE}-{value}` for the self-tests.
pub(crate) const QUESTIONNAIRE: &str = "inputs-questionnaire";

/// The width of the questionnaire: the showcase's own.
const WIDTH: Pixels = px(420.);

/// A question of [`QUESTIONS`].
struct Question {
    name: &'static str,
    title: &'static str,
    description: &'static str,
    /// Whether it must be answered: it then has no Skip button.
    required: bool,
    /// Whether it takes several answers.
    multiple: bool,
    /// Whether the user can type an answer of their own.
    typed: bool,
    /// Its answers, as `(value, label, detail)`.
    choices: &'static [(&'static str, &'static str, &'static str)],
}

/// The questions: names no two of which are the same, each with values no
/// two of which are, which `QuestionnaireState::new` asks for and a
/// self-test checks.
const QUESTIONS: [Question; 2] = [
    Question {
        name: "scheme",
        title: "Which colour scheme should the window follow?",
        description: "It can be changed at any time.",
        required: true,
        multiple: false,
        typed: false,
        choices: &[
            ("desktop", "The desktop's", "Light or dark, as it is now"),
            ("light", "Light", "Whatever the desktop shows"),
            ("dark", "Dark", "Whatever the desktop shows"),
        ],
    },
    Question {
        name: "parts",
        title: "Which parts should be drawn as the platform's?",
        description: "Choose any, or type what is missing.",
        required: false,
        multiple: true,
        typed: true,
        choices: &[
            ("colours", "Colours", "Fills, lines and texts"),
            ("sizes", "Sizes", "Heights, padding and corners"),
        ],
    },
];

/// The state of the sample.
pub(crate) struct QuestionnaireKit {
    state: Entity<QuestionnaireState>,
    /// What `QuestionnaireState::new` found wrong in the questions, which the
    /// sample then shows; `None` where it took them.
    failure: Option<QuestionnaireSchemaError>,
    _redraw: Subscription,
}

impl QuestionnaireKit {
    pub(crate) fn new(window: &mut Window, cx: &mut Context<Showcase>) -> Self {
        let typed = cx.new(|cx| InputState::new(window, cx).placeholder("Another part"));
        let questions = QUESTIONS
            .iter()
            .map(|question| {
                let definition = QuestionnaireItemDefinition::new(question.name, question.title)
                    .with_description(question.description)
                    .with_required(question.required)
                    .with_multiple(question.multiple)
                    .with_choices(question.choices.iter().map(|&(value, label, detail)| {
                        QuestionnaireChoiceDefinition::new(value, label).with_description(detail)
                    }));
                if question.typed {
                    definition.with_input(QuestionnaireInputDefinition::new(
                        typed.clone(),
                        "Another part",
                    ))
                } else {
                    definition
                }
            })
            .collect();
        let mut failure = None;
        let state = cx.new(|cx| {
            state_of(questions, &mut failure, cx).with_shortcuts(QuestionnaireShortcutMode::Letters)
        });
        let redraw = cx.observe(&state, |_, _, cx| cx.notify());
        Self {
            state,
            failure,
            _redraw: redraw,
        }
    }

    /// The questionnaire's state, for a self-test.
    #[cfg(test)]
    pub(crate) fn state(&self) -> &Entity<QuestionnaireState> {
        &self.state
    }

    /// What was wrong in the questions, for a self-test.
    #[cfg(test)]
    pub(crate) fn failure(&self) -> Option<&QuestionnaireSchemaError> {
        self.failure.as_ref()
    }
}

/// A state of `questions`. `QuestionnaireState::new` can refuse them, and
/// gpui makes an entity of a value alone, so where it does, its first error
/// goes to `failure` and the last question is left out until it takes the
/// rest. It refuses a name or a value given twice and two defaults of one
/// answer, so an empty list ends the loop at the latest.
pub(crate) fn state_of(
    mut questions: Vec<QuestionnaireItemDefinition>,
    failure: &mut Option<QuestionnaireSchemaError>,
    cx: &mut Context<QuestionnaireState>,
) -> QuestionnaireState {
    loop {
        match QuestionnaireState::new(questions.clone(), cx) {
            Ok(state) => return state,
            Err(error) => {
                failure.get_or_insert(error);
                questions.pop();
            }
        }
    }
}

/// gpui-component's `Questionnaire` over `kit`'s questions, each item its
/// title, its description, its answers and its error, the buttons below
/// refined by `geometry::button` and the field for a typed answer by
/// `geometry::input`. The first question's answers are upstream's own
/// content, the second's the showcase's, with a
/// `QuestionnaireChoiceDescription`.
pub(crate) fn questionnaire(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    kit: &QuestionnaireKit,
) -> Stateful<Div> {
    use native_theme_gpui::geometry;
    let state = &kit.state;
    let complete = state.read(cx).is_complete();
    let mut sample_info =
        info::questionnaire::questionnaire(cx.theme(), QUESTIONS.len(), kit.failure.as_ref());
    let button = native_value(cx, geometry::button, "button", &mut sample_info);
    let field = native_value(cx, geometry::input, "input", &mut sample_info);
    let items = QUESTIONS.iter().map(|question| {
        let name = question.name;
        let choices = question.choices.iter().map(|&(value, label, detail)| {
            let choice = QuestionnaireChoice::new(state, name, value);
            let choice = if question.multiple {
                choice
                    .child(div().text_color(cx.theme().foreground).child(label))
                    .child(QuestionnaireChoiceDescription::new().child(detail))
            } else {
                choice
            };
            div()
                .w_full()
                .debug_selector(move || format!("{QUESTIONNAIRE}-{value}"))
                .child(choice)
        });
        QuestionnaireItem::new(state, name)
            .child(QuestionnaireTitle::new(state, name))
            .child(QuestionnaireDescription::new(state, name))
            .child(QuestionnaireChoices::new(state, name).children(choices))
            .when(question.typed, |item| {
                item.child(refined(
                    QuestionnaireInput::new(state, name),
                    field.as_ref(),
                ))
            })
            .child(QuestionnaireError::new(state, name))
    });
    Questionnaire::new(state)
        .w(WIDTH)
        .child(QuestionnaireProgress::new(state))
        .children(items)
        .child(
            QuestionnaireActions::new(state)
                .child(refined(QuestionnairePrevious::new(state), button.as_ref()))
                .child(refined(QuestionnaireSkip::new(state), button.as_ref()))
                .child(refined(QuestionnaireNext::new(state), button.as_ref()))
                .child(refined(QuestionnaireSubmit::new(state), button.as_ref())),
        )
        .when(complete, |sample| {
            sample.child("All questions are answered.")
        })
        .when_some(kit.failure.as_ref(), |sample, failure| {
            sample.child(
                div()
                    .text_color(cx.theme().danger)
                    .child(SharedString::from(failure.to_string())),
            )
        })
        .info(ui, QUESTIONNAIRE, sample_info)
        .debug_selector(|| QUESTIONNAIRE.into())
}
