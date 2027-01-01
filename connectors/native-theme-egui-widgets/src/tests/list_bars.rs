//! The scroll bars of the drop-downs' open lists (the 0.8.3 spec's E13): `scrollbar.thumb` and
//! `scrollbar.track` as in every other view, the handle the focused view's, since an open list
//! has the keyboard (kde-more.md K233: while a `QComboBox`'s list is open the focus stays in
//! it).

use super::*;

use egui::Color32;
use native_theme_egui::native_theme::WidgetState as S;

use crate::combo_box::Item;
use crate::reads;

/// The three drop-downs whose rows this crate knows, each with a list that scrolls.
#[derive(Clone, Copy, Debug)]
enum Kind {
    Texts,
    Colors,
    Editable,
}

/// `kind` opened by a key under `theme`, in the pass after `last`.
fn opened(
    theme: &NtTheme,
    kind: Kind,
    last: impl Fn(&egui::FullOutput) -> egui::RawInput,
) -> Shown {
    opened_in(theme, kind, None, last)
}

/// [`opened`], its list in the application's `style` where one is given.
fn opened_in(
    theme: &NtTheme,
    kind: Kind,
    style: Option<&egui::style::StyleModifier>,
    last: impl Fn(&egui::FullOutput) -> egui::RawInput,
) -> Shown {
    let ctx = installed_still(theme);
    let (mut chosen, mut words) = (1, "Row 1".to_owned());
    let mut frame = |input| {
        response(&ctx, input, |ui| {
            let mut combo = ComboBox::from_id_salt("list").width(150.0);
            if let Some(style) = style {
                combo = combo.popup_style(style.clone());
            }
            match kind {
                Kind::Texts => combo.show_index(ui, &mut chosen, 40, |n| format!("Row {n}")),
                Kind::Colors => combo.show_index(ui, &mut chosen, 40, |n| {
                    Item::from(Color32::from_gray(u8::try_from(n).unwrap_or(u8::MAX)))
                }),
                Kind::Editable => {
                    combo
                        .show_editable(ui, &mut words, 40, |n| format!("Row {n}"))
                        .response
                }
            }
        })
    };
    let (_, field) = frame(idle());
    ctx.memory_mut(|m| m.request_focus(field.id));
    let _ = frame(idle());
    let _ = frame(pressed(egui::Key::F4));
    for _ in 0..4 {
        let _ = frame(idle());
    }
    let (out, _) = frame(idle());
    let _ = frame(last(&out));
    frame(idle())
}

type Shown = (egui::FullOutput, egui::Response);

/// The handle in `out`, filled as `scrollbar.thumb` in one of `states`.
fn handle(
    out: &egui::FullOutput,
    r: &native_theme_egui::native_theme::ResolvedTheme,
    state: S,
) -> Result<Option<egui::Rect>, String> {
    let fill = reads::fill_of(&r.scrollbar.thumb(state), "a handle")
        .map_err(|e| format!("{e:?}"))?
        .ok_or("no fill")?;
    Ok(rects(out)
        .into_iter()
        .find(|s| s.fill == fill)
        .map(|s| s.rect))
}

#[test]
fn an_open_lists_bar_is_the_focused_views() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    for kind in [Kind::Texts, Kind::Colors, Kind::Editable] {
        let (out, field) = opened(&theme, kind, |_| idle());
        let bar = handle(&out, &r, S::NONE)?.ok_or(format!("{kind:?}: no focused handle"))?;
        assert!(
            bar.top() >= field.rect.bottom(),
            "{kind:?}: {bar:?} {:?}",
            field.rect
        );
        assert_eq!(handle(&out, &r, S::UNFOCUSED_VIEW)?, None, "{kind:?}");
        // under the pointer
        let over = |out: &egui::FullOutput| {
            let at = handle(out, &r, S::NONE).ok().flatten();
            moved_to(at.map_or(egui::Pos2::ZERO, |bar| bar.center()))
        };
        let (out, _) = opened(&theme, kind, over);
        let lit = handle(&out, &r, S::HOVER | S::HOVER_WITHIN)?;
        assert_eq!(lit, Some(bar), "{kind:?}, under the pointer");
    }
    Ok(())
}

/// An open list that scrolls fades its rows at its bottom edge where the theme states
/// `layout.scroll_edge_fade`, and nowhere else: egui's own fade would hide the last row in view
/// under a theme that states nothing.
#[test]
fn an_open_lists_rows_fade_only_where_the_theme_states_it() {
    let model = "[widgets.combo_box]\ninteraction = \"q_combo_box\"\n";
    for (name, theme, fades) in edge_fades(model) {
        for kind in [Kind::Texts, Kind::Colors, Kind::Editable] {
            let (out, _) = opened(&theme, kind, |_| idle());
            let edges = faded_edges(&out);
            assert_eq!(
                edges.len(),
                usize::from(fades),
                "{name}, {kind:?}: {edges:?}"
            );
        }
    }
}

/// An open list in the application's own [`ComboBox::popup_style`] fades as that style says,
/// whatever the theme states: the editable drop-down's list took the theme's word over it.
#[test]
fn an_open_list_in_the_applications_style_fades_as_it_says() {
    let model = "[widgets.combo_box]\ninteraction = \"q_combo_box\"\n";
    for (name, theme, _) in edge_fades(model) {
        for (strength, fades) in [(0.5, true), (0.0, false)] {
            let style = egui::style::StyleModifier::new(move |style| {
                style.spacing.scroll.fade.strength = strength;
            });
            for kind in [Kind::Texts, Kind::Colors, Kind::Editable] {
                let (out, _) = opened_in(&theme, kind, Some(&style), |_| idle());
                let edges = faded_edges(&out);
                assert_eq!(
                    edges.len(),
                    usize::from(fades),
                    "{name}, {kind:?}, strength {strength}: {edges:?}"
                );
            }
        }
    }
}

fn moved_to(at: egui::Pos2) -> egui::RawInput {
    egui::RawInput {
        events: vec![egui::Event::PointerMoved(at)],
        ..idle()
    }
}
