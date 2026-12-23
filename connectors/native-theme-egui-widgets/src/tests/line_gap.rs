//! The gap the theme states between the lines of a widget's own label (`TextStyle::line_gap`,
//! kde-more.md K175): the first line where it is without one, each next one lower by it, and the
//! last one's room its own.

use super::*;

const GAPS: [f32; 2] = [3.0, -1.0];
const SCALES: [f32; 3] = [1.0, 1.25, 2.0];
const LABELS: [&str; 2] = ["Agree", "Agree\nor not"];

/// `preset` with `gap` between the lines of the text style `at`, a rule's of the widget `table`
/// or, where that is empty, the body's.
fn with_gap(preset: Preset, (table, at): (&str, &str), gap: f32) -> NtTheme {
    if table.is_empty() {
        return NtTheme::preset(preset)
            .with_transform(move |r| r.typography.body.line_gap = Some(gap));
    }
    let rule = format!("[[widgets.{table}.rules]]\nstates = []\n{at}.line_gap = {gap:?}\n");
    patched_theme(preset, &rule)
}

/// The lines' tops in the painted `text` from its own top, and its height.
fn lines(text: &egui::epaint::TextShape) -> (Vec<f32>, f32) {
    let rows = &text.galley.rows;
    (
        rows.iter().map(|row| row.pos.y).collect(),
        text.galley.size().y,
    )
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.01
}

/// The label of the widget `add` shows, in the style `home` under `preset`, with each gap at
/// every scale: its lines, and the widget `grown` by what they take more, where that is asked.
fn spaced(
    preset: Preset,
    home: (&str, &str),
    mut add: impl FnMut(&mut egui::Ui, &str) -> egui::Response,
    grown: bool,
) -> TestResult {
    for words in ["Agree\nor not", "Agree\nor not\nat all"] {
        for ppp in SCALES {
            let plain = with_gap(preset, home, 0.0);
            let (out, r) = rows::settled(&plain, ppp, |ui| add(ui, words));
            let (own, height) = lines(&painted_text(&out, words)?);
            for gap in GAPS {
                let case = format!("{home:?}: {words:?}, {gap} at {ppp}");
                let theme = with_gap(preset, home, gap);
                let (out, wide) = rows::settled(&theme, ppp, |ui| add(ui, words));
                let text = painted_text(&out, words)?;
                let (tops, higher) = lines(&text);
                assert_eq!(tops.len(), own.len(), "{case}");
                let mut last = 0.0;
                for ((at, top), own) in tops.iter().enumerate().zip(&own) {
                    last = (at as f32 * gap * ppp).round() / ppp;
                    assert!(close(*top, own + last), "{case}: {top}, not {own} + {last}");
                }
                assert!(close(higher, height + last), "{case}: {higher}");
                let bounds = text.galley.mesh_bounds;
                assert!(bounds.bottom() <= higher + 1.0, "{case}: {bounds:?}");
                if grown {
                    let more = wide.rect.height() - r.rect.height();
                    assert!((more - last).abs() < 0.51, "{case}: {more}, not {last}");
                }
            }
        }
        // one line has no gap
        let plain = with_gap(preset, home, 0.0);
        let one = |theme: &NtTheme, add: &mut dyn FnMut(&mut egui::Ui, &str) -> _| {
            let r: egui::Response = rows::settled(theme, 1.0, |ui| add(ui, LABELS[0])).1;
            r.rect
        };
        let gapped = with_gap(preset, home, 3.0);
        assert_eq!(one(&plain, &mut add), one(&gapped, &mut add), "{home:?}");
    }
    Ok(())
}

#[test]
fn a_buttons_lines_have_the_gap() -> TestResult {
    let push = |ui: &mut egui::Ui, words: &str| ui.add(Button::new(words));
    spaced(Preset::Adwaita, ("button", "label"), push, true)?;
    let tool = |ui: &mut egui::Ui, words: &str| ui.add(Button::new(words).kind(ButtonKind::Tool));
    spaced(Preset::KdeBreeze, ("toolbar", "button_label"), tool, true)
}

/// The gap counts before the label's box is rounded up to even (`button.even_label_box`): a
/// button of `n` lines is `n` lines, the gaps and the sides high, the next even number.
#[test]
fn a_buttons_even_box_counts_the_gap() -> TestResult {
    let height = |gap: f32, words: &str| {
        let theme = with_gap(Preset::KdeBreeze, ("button", "label"), gap);
        let (out, r) = rows::settled(&theme, 1.0, |ui| ui.add(Button::new(words)));
        painted_text(&out, words).map(|text| (text.galley.size().y, r.rect.height()))
    };
    let (_, one) = height(0.0, "Agree")?;
    for words in ["Agree\nor not", "Agree\nor not\nat all"] {
        let (own, plain) = height(0.0, words)?;
        let sides = plain - 2.0 * (0.5 * own).ceil();
        for gap in GAPS {
            let (text, button) = height(gap, words)?;
            let between = words.matches('\n').count() as f32 * gap;
            assert!(close(text, own + between), "{words:?}, {gap}: {text}");
            assert_eq!(
                button - sides,
                2.0 * (0.5 * text).ceil(),
                "{words:?}, {gap}"
            );
            assert!(button > one);
        }
    }
    Ok(())
}

#[test]
fn a_switchs_lines_have_the_gap() -> TestResult {
    let add = |ui: &mut egui::Ui, words: &str| ui.add(Switch::new(&mut true).label(words));
    spaced(Preset::Adwaita, ("switch", "label"), add, true)
}

#[test]
fn an_expanders_lines_have_the_gap() -> TestResult {
    let add =
        |ui: &mut egui::Ui, words: &str| Expander::new(words).show(ui, |_| ()).header_response;
    spaced(Preset::KdeBreeze, ("expander", "header_label"), add, true)
}

#[test]
fn a_sliders_lines_have_the_gap() -> TestResult {
    let add = |ui: &mut egui::Ui, words: &str| {
        ui.add(Slider::new(&mut 2.0, 0.0..=9.0).label(words.to_owned()))
    };
    spaced(Preset::KdeBreeze, ("", "body"), add, true)
}

#[test]
fn a_links_lines_have_the_gap() -> TestResult {
    let add = |ui: &mut egui::Ui, words: &str| ui.add(crate::links::link(ui, words));
    spaced(Preset::KdeBreeze, ("link", "label"), add, true)
}

/// Without a gap the lines of a slider's label and of a link are the theme's line apart, where
/// egui's own label and link have their face's row.
#[test]
fn a_plain_labels_lines_are_the_themes_line_apart() -> TestResult {
    let words = "Agree\nor not";
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let resolved = light(&theme);
    let line = resolved.typography.body.line_height;
    let rest = native_theme_egui::native_theme::WidgetState::NONE;
    assert_eq!(resolved.link.label(rest).line_height, line);
    let slider = |ui: &mut egui::Ui| ui.add(Slider::new(&mut 2.0, 0.0..=9.0).label(words));
    let link = |ui: &mut egui::Ui| ui.add(crate::links::link(ui, words));
    let own = |ui: &mut egui::Ui| ui.label(words);
    let second = |add: &dyn Fn(&mut egui::Ui) -> egui::Response| -> Result<f32, String> {
        let (out, _) = rows::settled(&theme, 1.0, add);
        let (tops, _) = lines(&painted_text(&out, words)?);
        tops.get(1).copied().ok_or(format!("one line: {tops:?}"))
    };
    for (name, add) in [
        (
            "slider",
            &slider as &dyn Fn(&mut egui::Ui) -> egui::Response,
        ),
        ("link", &link),
    ] {
        let top = second(add)?;
        assert!((top - line).abs() < 1.0, "{name}: {top}, not {line}");
    }
    assert!(line - second(&own)? > 1.0, "egui's own is as far apart");
    Ok(())
}

/// In both of its forms, each segment in a box of its own and all in one frame.
#[test]
fn a_segments_lines_have_the_gap() -> TestResult {
    for preset in [Preset::KdeBreeze, Preset::Adwaita] {
        let add =
            |ui: &mut egui::Ui, words: &str| ui.add(SegmentedControl::new(&mut 0, [words, "Week"]));
        spaced(preset, ("segmented_control", "label"), add, false)?;
    }
    Ok(())
}

/// A link's text that wraps at its room has the gap between the lines egui breaks it into, in a
/// `Ui` that lays out from the right at the right end.
#[test]
fn a_wrapped_links_lines_have_the_gap() -> TestResult {
    let words = "A longer text than there is room for in this place";
    for align in [egui::Align::Min, egui::Align::Max] {
        let mut sides = Vec::new();
        let mut tops = Vec::new();
        for gap in [0.0, 3.0] {
            let theme = with_gap(Preset::KdeBreeze, ("link", "label"), gap);
            let (out, r) = rows::settled(&theme, 1.0, |ui| {
                ui.set_max_width(120.0);
                ui.with_layout(egui::Layout::top_down(align), |ui| {
                    ui.add(crate::links::link(ui, words))
                })
                .inner
            });
            let text = painted_text(&out, words)?;
            sides.push((text.pos.x, r.rect.x_range()));
            tops.push(lines(&text).0);
        }
        let [own, gapped] = tops.as_slice() else {
            return Err("two gaps".into());
        };
        assert!(own.len() > 1, "the text wraps");
        assert_eq!(own.len(), gapped.len());
        for (at, (own, gapped)) in own.iter().zip(gapped).enumerate() {
            assert!(
                close(*gapped, own + 3.0 * at as f32),
                "{align:?}, line {at}"
            );
        }
        assert_eq!(sides[0], sides[1], "{align:?}");
    }
    Ok(())
}
