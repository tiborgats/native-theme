//! A tab's and a segment's box drawn its part's margin from the place it takes.

use super::*;

use crate::tab::{drawn_box, label_on_row};

const WORDS: [&str; 3] = ["First", "Second", "Third"];

const RED: egui::Color32 = egui::Color32::from_rgb(255, 0, 0);
const GREEN: egui::Color32 = egui::Color32::from_rgb(0, 255, 0);
const BLUE: egui::Color32 = egui::Color32::from_rgb(0, 0, 255);

/// `a` and `b` are one rectangle, but for egui's rounding.
fn alike(a: egui::Rect, b: egui::Rect) -> bool {
    (a.min - b.min).length() < 0.6 && (a.max - b.max).length() < 0.6
}

/// The places and the drawn boxes of a row of [`WORDS`], the second tab selected, and the pass.
fn tabs(
    ctx: &egui::Context,
    input: egui::RawInput,
) -> (egui::FullOutput, Vec<(egui::Rect, egui::Rect)>) {
    let mut places = Vec::new();
    let out = pass(ctx, input, |ui| {
        places.clear();
        ui.horizontal(|ui| {
            ui.native_scope(Role::Tab, RoleVariant::Normal, |ui| {
                for (i, words) in WORDS.into_iter().enumerate() {
                    let on = i == 1;
                    let tab =
                        label_on_row(ui, on, |ui| ui.add(egui::Button::new(words).selected(on)));
                    places.push((tab.rect, drawn_box(ui, on, &tab)));
                }
            })
        });
    });
    (out, places)
}

/// The selected tab's box reaches 3 left, 1 up and 2 right of its place and lies over both
/// neighbours, a hovered one's is 4 inside on every side; the places and the labels are those of
/// a theme without the margins. Without the code each box fills its place and the third tab's
/// covers the second's.
#[test]
fn a_tabs_box_is_drawn_its_margin_from_its_place() -> TestResult {
    const FILLS: &str = "[widgets.tab]\nitem_gap = 0.0\n\
        [[widgets.tab.rules]]\ntab.fill = \"#00ff00\"\n\
        [[widgets.tab.rules]]\nstates = [\"hover\"]\ntab.fill = \"#0000ff\"\n\
        [[widgets.tab.rules]]\nstates = [\"selected\"]\ntab.fill = \"#ff0000\"\n";
    const MARGINS: &str = "[[widgets.tab.rules]]\nstates = [\"hover\"]\n\
        tab.margin = { top = 4.0, right = 4.0, bottom = 4.0, left = 4.0 }\n\
        [[widgets.tab.rules]]\nstates = [\"selected\"]\n\
        tab.margin = { top = -1.0, right = -2.0, bottom = 0.0, left = -3.0 }\n";
    let plain = installed_still(&patched_theme(Preset::Adwaita, FILLS));
    let theme = patched_theme(Preset::Adwaita, &format!("{FILLS}{MARGINS}"));
    let ctx = installed_still(&theme);
    let (plain_out, plain) = tabs(&plain, idle());
    let (out, laid) = tabs(&ctx, idle());
    for ((place, _), (own, _)) in laid.iter().zip(&plain) {
        assert_eq!(place, own, "the places stay");
    }
    let label = |out: &egui::FullOutput| painted_text(out, WORDS[1]).map(|label| label.pos);
    assert_eq!(label(&out)?, label(&plain_out)?, "the label stays");

    let [(first, _), (second, drawn), (third, _)] = laid[..] else {
        return Err(format!("{laid:?}").into());
    };
    let want = egui::Rect::from_min_max(
        second.min - egui::vec2(3.0, 1.0),
        second.max + egui::vec2(2.0, 0.0),
    );
    assert!(alike(drawn, want), "{drawn:?}, not {want:?}");
    let painted = rects(&out);
    let order = |color: egui::Color32, at: egui::Rect| {
        painted
            .iter()
            .position(|s| s.fill == color && alike(s.rect, at))
            .ok_or(format!("no {color:?} at {at:?}: {painted:?}"))
    };
    let chosen = order(RED, want)?;
    assert!(order(GREEN, first)? < chosen, "over the first");
    assert!(order(GREEN, third)? < chosen, "over the third");

    let _ = tabs(&ctx, pointer(third.center(), false));
    let (out, laid) = tabs(&ctx, idle());
    let (_, inset) = laid.last().copied().ok_or("no third tab")?;
    assert!(alike(inset, third.shrink(4.0)), "{inset:?}");
    let lit = rects(&out).into_iter().find(|s| s.fill == BLUE);
    let lit = lit.ok_or("no hovered box")?.rect;
    assert!(alike(lit, third.shrink(4.0)), "{lit:?}");
    Ok(())
}

/// The chosen segment's box reaches 2 over its place, in a control of boxes and in one frame, its
/// place, its neighbours' and its label as without the margin. Without the code it fills its
/// place.
#[test]
fn a_segments_box_is_drawn_its_margin_from_its_place() -> TestResult {
    const FILL: &str = "[[widgets.segmented_control.rules]]\nstates = [\"selected\"]\n\
        segment.fill = \"#ff0000\"\n";
    const MARGIN: &str = "[[widgets.segmented_control.rules]]\nstates = [\"selected\"]\n\
        segment.margin = { top = -2.0, right = -2.0, bottom = -2.0, left = -2.0 }\n";
    for framed in [false, true] {
        let shown = |patch: &str| -> Result<_, String> {
            let theme = patched_theme(Preset::KdeBreeze, patch).with_transform(move |r| {
                if framed {
                    r.segmented_control.segment_gap = None;
                }
            });
            let ctx = installed_still(&theme);
            let add = |ui: &mut egui::Ui| ui.add(SegmentedControl::new(&mut 1, WORDS));
            let (out, control) = response(&ctx, idle(), add);
            let parts = Parts::of(&control).ok_or("no parts")?;
            let places: Vec<_> = (0..WORDS.len())
                .map(|i| parts.get(&format!("segment_{i}")))
                .collect();
            let red: Vec<egui::Rect> = rects(&out)
                .into_iter()
                .filter(|s| s.fill == RED)
                .map(|s| s.rect)
                .collect();
            Ok((places, painted_text(&out, WORDS[1])?.pos, red))
        };
        let (places, label, _) = shown(FILL)?;
        let (own, own_label, red) = shown(&format!("{FILL}{MARGIN}"))?;
        assert_eq!((&own, own_label), (&places, label), "framed: {framed}");
        let place = own[1].ok_or("no second segment")?;
        // the fill of a box ends where its line, 1 wide and outside it, begins (kde-more.md K27)
        let line = if framed { 0.0 } else { 1.0 };
        let [drawn] = red[..] else {
            return Err(format!("framed: {framed}: {red:?}").into());
        };
        let grown = 0.5 * (drawn.size() - place.size()) + egui::Vec2::splat(line);
        // each edge on the nearest whole pixel
        assert!(
            (drawn.center() - place.center()).length() < 0.6
                && (grown.x - 2.0).abs() <= 0.5
                && (grown.y - 2.0).abs() <= 0.5,
            "framed: {framed}: {drawn:?} of {place:?}"
        );
    }
    Ok(())
}
