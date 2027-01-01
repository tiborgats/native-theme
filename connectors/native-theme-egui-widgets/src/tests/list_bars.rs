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
        // an editable drop-down's list stands under a plain box's frame, its margin further in
        // (kde-more.md K981)
        let inset = match kind {
            Kind::Editable => r.combo_box.field(S::NONE).margin.bottom,
            Kind::Texts | Kind::Colors => 0.0,
        };
        assert!(
            bar.top() >= field.rect.bottom() - inset,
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

/// Where a move of the pointer in the view shows a bar laid over the content
/// (`scrollbar.reveal`), one over an open list's rows shows the list's, which was hidden 2000 ms
/// after the list scrolled to its chosen row. Without the list's own rectangle only a scroll does.
#[test]
fn a_move_over_an_open_lists_rows_shows_its_bar() -> TestResult {
    let theme = patched_theme(
        Preset::KdeBreeze,
        "[widgets.scrollbar]\noverlay_mode = true\nreveal = \"scroll_or_pointer\"\n\
         [[widgets.scrollbar.rules]]\nthumb.fill = \"#ff0000\"\n",
    )
    .with_transform(|r| r.timings.scrollbar_auto_hide_ms = Some(2000));
    let ctx = installed_still(&theme);
    let mut chosen = 1;
    let mut frame = |time: f64, input: egui::RawInput| {
        let input = egui::RawInput {
            time: Some(time),
            ..input
        };
        response(&ctx, input, |ui| {
            let combo = ComboBox::from_id_salt("list").width(150.0);
            combo.show_index(ui, &mut chosen, 40, |n| format!("Row {n}"))
        })
    };
    let red = |out: &egui::FullOutput| {
        let fills = rects(out).into_iter().map(|s| s.fill);
        fills
            .filter(|c| c.r() > 0 && c.g() == 0 && c.b() == 0)
            .count()
    };
    let (_, field) = frame(0.0, idle());
    ctx.memory_mut(|m| m.request_focus(field.id));
    let _ = frame(0.1, idle());
    let _ = frame(0.2, pressed(egui::Key::F4));
    for time in [0.3, 0.4, 5.0, 5.1] {
        let _ = frame(time, idle());
    }
    let (out, _) = frame(5.5, idle());
    let row = flat(&out.shapes)
        .into_iter()
        .find_map(|shape| match shape {
            egui::Shape::Text(text) if text.galley.text() == "Row 3" => {
                Some(text.visual_bounding_rect().center())
            }
            _ => None,
        })
        .ok_or("no list")?;
    assert_eq!(red(&out), 0, "past the wait");
    let _ = frame(6.0, moved_to(row));
    let _ = frame(6.3, idle());
    let (out, _) = frame(6.6, idle());
    assert!(red(&out) > 0, "after the move");
    let _ = frame(9.0, idle());
    let (out, _) = frame(9.5, idle());
    assert_eq!(red(&out), 0, "past the wait again");
    Ok(())
}

/// The bar laid over an open list's rows is taken on all of its width: a press 5.5 beside its
/// handle, 1 from the bar's far edge, near the handle's bottom, holds it where it is, and it goes
/// with the pointer. Without `ScrollBars::popup_style` egui senses the handle's own strip alone:
/// it gives the press to nothing, or to the strip near it and the handle's middle jumps there.
#[test]
fn an_open_lists_bar_is_taken_at_its_edge() -> TestResult {
    let theme = patched_theme(
        Preset::KdeBreeze,
        "[widgets.scrollbar]\noverlay_mode = true\n\
         [[widgets.scrollbar.rules]]\nthumb.fill = \"#ff0000\"\n",
    );
    let ctx = installed_still(&theme);
    let mut chosen = 1;
    let mut frame = |time: f64, input: egui::RawInput| {
        let input = egui::RawInput {
            time: Some(time),
            ..input
        };
        response(&ctx, input, |ui| {
            let combo = ComboBox::from_id_salt("list").width(150.0);
            combo.show_index(ui, &mut chosen, 40, |n| format!("Row {n}"))
        })
    };
    let red = |out: &egui::FullOutput| {
        let mut boxes = rects(out).into_iter();
        boxes
            .find(|s| s.fill.r() > 0 && s.fill.g() == 0 && s.fill.b() == 0)
            .map(|s| s.rect)
    };
    let (_, field) = frame(0.0, idle());
    ctx.memory_mut(|m| m.request_focus(field.id));
    let _ = frame(0.1, idle());
    let _ = frame(0.2, pressed(egui::Key::F4));
    for time in [0.3, 0.4, 0.5] {
        let _ = frame(time, idle());
    }
    // the pointer in the list shows the bar
    let inside = field.rect.center_bottom() + egui::vec2(0.0, 40.0);
    let _ = frame(1.0, moved_to(inside));
    let _ = frame(1.5, idle());
    let (out, _) = frame(2.0, idle());
    let before = red(&out).ok_or("no bar")?;
    let at = egui::pos2(before.right() + 5.5, before.bottom() - 3.0);
    let down = at + egui::vec2(0.0, 20.0);
    let _ = frame(3.0, moved_to(at));
    let _ = frame(3.1, pointer(at, true));
    let _ = frame(3.2, moved_to(down));
    let _ = frame(3.3, pointer(down, false));
    let _ = frame(4.0, moved_to(inside));
    let _ = frame(4.5, idle());
    let (out, _) = frame(5.0, idle());
    let after = red(&out).ok_or("no bar after the drag")?;
    let gone = after.top() - before.top();
    assert!((gone - 20.0).abs() <= 1.0, "{before:?}, {after:?}");
    Ok(())
}

fn moved_to(at: egui::Pos2) -> egui::RawInput {
    egui::RawInput {
        events: vec![egui::Event::PointerMoved(at)],
        ..idle()
    }
}
