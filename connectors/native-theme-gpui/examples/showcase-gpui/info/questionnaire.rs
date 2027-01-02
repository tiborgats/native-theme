//! What the Inputs page's `Questionnaire` reports about itself.

use gpui_component::{questionnaire::QuestionnaireSchemaError, theme::Theme};

use super::{WidgetInfo, claim};

/// The `Questionnaire` of `questions` questions
/// (`demo::questionnaire::questionnaire`), its parts reporting through it;
/// `failure` is what its state refused in them. The geometry lines of its
/// buttons and of its field are recorded where the builders are applied.
pub fn questionnaire(
    t: &Theme,
    questions: usize,
    failure: Option<&QuestionnaireSchemaError>,
) -> WidgetInfo {
    let info = WidgetInfo::new("Questionnaire")
        .color(claim(
            "progress",
            "muted_foreground",
            t.muted_foreground,
            "gpui-component/questionnaire/components.rs:426",
        ))
        .color(claim(
            "title",
            "foreground",
            t.foreground,
            "gpui-component/questionnaire/components.rs:514",
        ))
        .color(claim(
            "description",
            "muted_foreground",
            t.muted_foreground,
            "gpui-component/questionnaire/components.rs:521",
        ))
        .color(claim(
            "answer's line",
            "input",
            t.input,
            "gpui-component/questionnaire/components.rs:796",
        ))
        .color(claim(
            "chosen answer's line, primary at 40%",
            "primary",
            t.primary.opacity(0.4),
            "gpui-component/questionnaire/components.rs:794",
        ))
        .color(claim(
            "answer's line while its question shows an error, destructive (questionnaire/components.rs:792)",
            "danger",
            t.danger,
            "gpui-component/theme/mod.rs:596",
        ))
        .color(claim(
            "chosen answer's fill",
            "muted",
            t.muted,
            "gpui-component/questionnaire/components.rs:799",
        ))
        .color(claim(
            "answer's fill under the pointer, muted at 50%",
            "muted",
            t.muted.opacity(0.5),
            "gpui-component/questionnaire/components.rs:817",
        ))
        .color(claim(
            "answer's text",
            "foreground",
            t.foreground,
            "gpui-component/questionnaire/components.rs:952",
        ))
        .color(claim(
            "answer's detail",
            "muted_foreground",
            t.muted_foreground,
            "gpui-component/questionnaire/components.rs:958",
        ))
        .color(claim(
            "chosen indicator",
            "primary",
            t.primary,
            "gpui-component/questionnaire/components.rs:879",
        ))
        .color(claim(
            "mark in it",
            "primary_foreground",
            t.primary_foreground,
            "gpui-component/questionnaire/components.rs:876",
        ))
        .color(claim(
            "shortcut badge, fill",
            "background",
            t.background,
            "gpui-component/questionnaire/components.rs:981",
        ))
        .color(claim(
            "shortcut badge, line",
            "input",
            t.input,
            "gpui-component/questionnaire/components.rs:982",
        ))
        .color(claim(
            "shortcut badge, text",
            "muted_foreground",
            t.muted_foreground,
            "gpui-component/questionnaire/components.rs:983",
        ))
        .color(claim(
            "error, destructive (questionnaire/components.rs:1248)",
            "danger",
            t.danger,
            "gpui-component/theme/mod.rs:596",
        ));
    let info = if t.is_dark() {
        info.color(claim(
            "answer's fill, input at 20%",
            "input",
            t.input.opacity(0.2),
            "gpui-component/questionnaire/components.rs:801",
        ))
    } else {
        info.not_themeable(
            "answer's fill",
            "none in a light theme (gpui-component/questionnaire/components.rs, style_choice_card)",
        )
    };
    let info = info
        .not_themeable("sizes", "its gaps, padding, indicators and badges are sums of the spacing tokens, which are constants, and its texts the typography tokens of one Size (gpui-component/questionnaire/components.rs, QuestionnaireMetrics)")
        .not_themeable("answers", "cards of upstream's own, which take a StyleRefinement each; native-theme states no questionnaire, and the cards are neither its radio nor its check box")
        .not_themeable("own icons", super::own_icons("the mark of a chosen answer among several, Check (gpui-component/questionnaire/components.rs, QuestionnaireChoice::render)"))
        .instance("questions", format!("{questions}, shown one at a time: the first takes one answer and must have it, the second takes several and one the user types"))
        .instance("keys", "the letter beside an answer chooses it, except in the field, which takes it as text. Up and Down move between answers, out of the field only while it is empty. Left goes back a question and Right on where the answer allows it, but on an answer of a question that takes one they move between its answers. Enter goes on from a chosen answer or from the field once filled in, Ctrl+Enter (Cmd+Enter on macOS) from anywhere in the question (gpui-base/questionnaire/keyboard.rs, handle_key_down)")
        .instance("buttons and field", "QuestionnairePrevious, QuestionnaireSkip, QuestionnaireNext and QuestionnaireSubmit are upstream's outline and primary Buttons, and QuestionnaireInput its Input, each in the theme's geometry");
    match failure {
        Some(failure) => info.instance(
            "refused",
            format!("QuestionnaireState::new refused the questions: {failure}"),
        ),
        None => info,
    }
}
