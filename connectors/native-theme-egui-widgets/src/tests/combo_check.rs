//! The mark of the chosen row of a drop-down's open list, and the list's stated greatest height.

use super::combo_first_row::rows_in;
use super::*;

use native_theme_egui::native_theme::{Direction, MarkShape, MotionPreference, WidgetState};

const RED: &str = "[[widgets.combo_box.rules]]\nitem_check = { size = 8.0, color = \"#ff0000\" }\n";

/// `preset` with `patch` and a check mark as wide and high as its square, in no place but the
/// patch's.
fn theme(preset: Preset, patch: &str) -> NtTheme {
    let placed = patch.contains("item_check_placement");
    patched_theme(preset, patch).with_transform(move |r| {
        if !placed {
            r.combo_box.item_check_placement = None;
        }
        r.marks.check = Some(MarkShape::Boxes {
            boxes: [[0.0, 0.0, 1.0, 1.0]].into(),
            corner_radius: 0.0,
        });
    })
}

/// What the three rows of a list show, "Alpha" chosen: each text's left edge, and the marks, 8 a
/// side: the distance from the chosen row's left and right edge and from the middle of its
/// content, and the colour.
type Shown = ([f32; 3], Vec<([f32; 3], egui::Color32)>);

fn shown(theme: &NtTheme) -> Result<Shown, String> {
    shown_in(theme, Direction::Ltr)
}

/// [`shown`] in the reading direction `direction`.
fn shown_in(theme: &NtTheme, direction: Direction) -> Result<Shown, String> {
    let (out, rows) = rows_in(theme, direction, idle())?;
    let mut lefts = [f32::NAN; 3];
    for shape in flat(&out.shapes) {
        if let egui::Shape::Text(text) = shape {
            for (left, name) in lefts.iter_mut().zip(["Alpha", "Bravo", "Charlie"]) {
                if text.galley.text() == name {
                    *left = text.pos.x;
                }
            }
        }
    }
    let [first, second, _] = &rows;
    let middle = first.rect.top() + 0.5 * second.rect.height();
    let marks = rects(&out)
        .into_iter()
        .filter(|s| (s.rect.width() - 8.0).abs() < 0.01 && (s.rect.height() - 8.0).abs() < 0.01)
        .map(|s| {
            let left = s.rect.left() - first.rect.left();
            let right = first.rect.right() - s.rect.right();
            ([left, right, s.rect.center().y - middle], s.fill)
        })
        .collect();
    Ok((lefts, marks))
}

/// The chosen row's mark 5 from its leading edge, every row's text 20 further in; from right to
/// left at the other edge. Without its reader no row has a mark and no text moves. A colour
/// alone, no place stated, draws nothing.
#[test]
fn the_chosen_rows_mark_stands_before_every_rows_text() -> TestResult {
    let place = format!(
        "[widgets.combo_box]\nitem_check_placement = {{ leading = {{ inset = 5.0, room = 20.0 }} }}\n{RED}"
    );
    for preset in [Preset::KdeBreeze, Preset::Adwaita, Preset::MacosTahoe] {
        let (without, none) = shown(&theme(preset, RED))?;
        assert!(none.is_empty(), "{preset:?}: {none:?}");
        let (with, marks) = shown(&theme(preset, &place))?;
        for (with, without) in with.into_iter().zip(without) {
            assert!(
                (with - without - 20.0).abs() < 1.01,
                "{preset:?}: {with} {without}"
            );
        }
        let [([left, _, off], color)] = marks[..] else {
            return Err(format!("{preset:?}: one mark, not {marks:?}").into());
        };
        assert!((left - 5.0).abs() < 0.51, "{preset:?}: {left}");
        assert!(off.abs() < 0.51, "{preset:?}: {off}");
        assert_eq!(color, egui::Color32::RED, "{preset:?}");
    }
    Ok(())
}

/// Where the theme states neither the list nor its row (iOS 13), a row is laid as egui lays it,
/// from the left from right to left too, and the mark stands in the room the row leaves it, not
/// at the other edge.
#[test]
fn a_mark_stands_in_its_room_in_a_row_egui_lays() -> TestResult {
    let place = format!(
        "[widgets.combo_box]\nitem_check_placement = {{ leading = {{ inset = 5.0, room = 20.0 }} }}\n{RED}"
    );
    let theme = theme(Preset::Ios13, &place);
    let r = light(&theme);
    let stated = [
        r.combo_box.list(WidgetState::NONE).stated,
        r.combo_box.item(WidgetState::HOVER).stated,
    ];
    assert!(stated.iter().all(|s| s.is_empty()), "the case: {stated:?}");
    let want = shown(&theme)?;
    let [([left, _, _], _)] = want.1[..] else {
        return Err(format!("one mark, not {:?}", want.1).into());
    };
    assert!((left - 5.0).abs() < 0.51, "{left}");
    assert_eq!(shown_in(&theme, Direction::Rtl)?, want);
    Ok(())
}

/// A trailing mark ends at the row's trailing padding, 10 here, and no text moves; without a
/// colour of its own it has the row's text's.
#[test]
fn a_trailing_mark_ends_at_the_rows_padding_in_the_texts_colour() -> TestResult {
    let patch = "[widgets.combo_box]\nitem_check_placement = \"trailing\"\n\
        row_padding = { top = 4.0, right = 10.0, bottom = 4.0, left = 10.0 }\n\
        first_row_padding = { top = 4.0, right = 10.0, bottom = 5.0, left = 10.0 }\n\
        [[widgets.combo_box.rules]]\nitem_check.size = 8.0\n\
        item_label.color = \"#00ff00\"\n\
        [[widgets.combo_box.rules]]\nstates = [\"hover\"]\nitem_label.color = \"#0000ff\"\n";
    let bare = patch.replacen("item_check_placement = \"trailing\"\n", "", 1);
    let (without, _) = shown(&theme(Preset::KdeBreeze, &bare))?;
    let (with, marks) = shown(&theme(Preset::KdeBreeze, patch))?;
    assert_eq!(with, without);
    let [([_, right, off], color)] = marks[..] else {
        return Err(format!("one mark, not {marks:?}").into());
    };
    assert!((right - 10.0).abs() < 0.51, "{right}");
    assert!(off.abs() < 0.51, "{off}");
    assert_eq!(color, egui::Color32::BLUE);
    Ok(())
}

/// The open list's height, of `rows` rows.
fn list_height(theme: &NtTheme, rows: usize) -> Result<f32, String> {
    let ctx = installed_atlas(&atlas_of(theme, |c| {
        c.with_motion(MotionPreference::Reduced)
    }));
    let frame = |input: egui::RawInput| {
        response(&ctx, input, |ui| {
            let combo = ComboBox::from_id_salt("list").selected_text("Row 0");
            combo.show_index(ui, &mut 0, rows, |i| format!("Row {i}"))
        })
        .1
    };
    let centre = frame(idle()).rect.center();
    let _ = frame(pointer(centre, true));
    let _ = frame(pointer(centre, false));
    let _ = frame(idle());
    let _ = frame(idle());
    let popup = ctx.memory(|m| {
        let layers = m.areas().visible_layer_ids();
        let mut lists = layers
            .into_iter()
            .filter(|layer| layer.order == egui::Order::Foreground);
        lists.find_map(|layer| m.area_rect(layer.id))
    });
    popup.map(|list| list.height()).ok_or("no list".to_owned())
}

/// The list of twelve rows is 120 high, its padding in it, where the theme states that, and as
/// high as the theme's `max_rows` where those are lower. Without the reader it is ten rows high.
#[test]
fn a_list_is_no_higher_than_stated() -> TestResult {
    let high = |most: f32| {
        let patch = format!("[[widgets.combo_box.rules]]\nlist.max_size = [\"none\", {most:?}]\n");
        theme(Preset::KdeBreeze, &patch)
    };
    let own = list_height(&NtTheme::preset(Preset::KdeBreeze), 12)?;
    assert!(own > 200.0, "{own}");
    let low = list_height(&high(120.0), 12)?;
    assert!((low - 120.0).abs() < 1.01, "{low}");
    assert_eq!(list_height(&high(1000.0), 12)?, own);
    let r = light(&high(120.0));
    assert_eq!(r.combo_box.list(WidgetState::NONE).max_size[1], Some(120.0));
    Ok(())
}
