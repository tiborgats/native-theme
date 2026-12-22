//! Every widget from right to left (kde-more.md K246): the mirror image of itself from left to
//! right, each part as far from the other edge, its letters and pictures as they are; a field's
//! text stays at the left, where its own direction puts it.

use super::*;

use native_theme_egui::native_theme::Direction;

use crate::check_box::CheckBox;
use crate::combo_box;
use crate::dialog::{Dialog, buttons};
use crate::group_box::group_box;
use crate::menu::Item;
use crate::slider::{RangeSlider, TickSide};

/// A widget's rectangle and what it draws there.
type Drawn = (egui::Rect, Vec<(String, egui::Rect)>);

/// What `shape` shows and where: a text by its words and its advance, a picture by its place.
fn ink(shape: &egui::Shape) -> Option<(String, egui::Rect)> {
    let rect = shape.visual_bounding_rect();
    let name = match shape {
        egui::Shape::Noop => return None,
        egui::Shape::Text(text) => {
            let place = text.galley.rect.translate(text.pos.to_vec2());
            return Some((format!("text {}", text.galley.text()), place));
        }
        egui::Shape::Rect(r) if r.brush.is_some() => "picture",
        egui::Shape::Rect(r) => {
            if r.fill == egui::Color32::TRANSPARENT && r.stroke.is_empty() {
                return None;
            }
            "box"
        }
        _ => "mark",
    };
    let seen = rect.is_finite() && rect.is_positive();
    seen.then(|| (name.to_owned(), rect))
}

/// The fourth pass of `add` alone in a window `direction` reads, under `theme`: a table laid
/// further right by the room its last pass left knows where its titles stand a pass later.
fn drawn(
    theme: &NtTheme,
    direction: Direction,
    add: &dyn Fn(&mut egui::Ui) -> egui::Response,
) -> Drawn {
    let ctx = installed_atlas(&atlas_of(theme, |c| c.with_direction(direction)));
    ctx.all_styles_mut(|style| style.animation_time = 0.0);
    let mut last = None;
    for at_time in [1.0, 2.0, 3.0, 4.0] {
        last = Some(response(&ctx, at(at_time), |ui| {
            ui.set_max_width(300.0);
            add(ui)
        }));
    }
    let (out, widget) = last.unwrap();
    let all = flat(&out.shapes);
    let shapes = all.iter().filter_map(ink);
    let rect = widget.rect;
    let inside = |(_, place): &(String, egui::Rect)| rect.expand(2.0).contains_rect(*place);
    (rect, shapes.filter(inside).collect())
}

/// `place` from the left edge of `widget` and down from its top, seen from the right edge where
/// `mirrored`.
fn places(widget: egui::Rect, place: egui::Rect, mirrored: bool) -> [f32; 4] {
    let (left, right) = (place.left() - widget.left(), widget.right() - place.right());
    let (start, end) = if mirrored {
        (right, left)
    } else {
        (left, right)
    };
    let (top, bottom) = (place.top() - widget.top(), place.bottom() - widget.top());
    [start, end, top, bottom]
}

/// Whether all of `from_left` is in `from_right` at its place from the other edge, and nothing
/// else is there; and whether any of it stands elsewhere than its own mirror image. A left or
/// right edge may be two pixels off: a text's width is no whole number, and what stands beside it
/// is drawn on whole pixels. Nothing moves up or down.
fn is_mirrored(from_left: &Drawn, from_right: &Drawn) -> Result<bool, String> {
    let ((own, parts), (other, left)) = (from_left, from_right);
    if (own.size() - other.size()).abs().max_elem() > 0.01 {
        return Err(format!("{own:?} and {other:?}"));
    }
    let mut left = left.clone();
    let near = |a: [f32; 4], b: [f32; 4]| {
        let most = [2.01, 2.01, 0.01, 0.01];
        let off = a.iter().zip(b).map(|(a, b)| (a - b).abs());
        off.zip(most).all(|(off, most)| off < most)
    };
    let mut moved = false;
    for (name, place) in parts {
        let wanted = places(*own, *place, false);
        let found = left
            .iter()
            .position(|(n, p)| n == name && near(places(*other, *p, true), wanted));
        let Some(found) = found else {
            return Err(format!(
                "{name} at {wanted:?} not among {left:?} of {other:?}"
            ));
        };
        left.remove(found);
        moved |= !near(places(*own, *place, true), wanted);
    }
    if left.is_empty() {
        Ok(moved)
    } else {
        Err(format!("besides {left:?}"))
    }
}

fn icon() -> egui::Image<'static> {
    let texture = egui::load::SizedTexture::new(egui::TextureId::User(3), [16.0, 16.0]);
    egui::Image::from_texture(texture).alt_text("Open")
}

type Add = Box<dyn Fn(&mut egui::Ui) -> egui::Response>;

fn each() -> Vec<(&'static str, Add)> {
    fn row(
        name: &'static str,
        add: impl Fn(&mut egui::Ui) -> egui::Response + 'static,
    ) -> (&'static str, Add) {
        (name, Box::new(add))
    }
    vec![
        row("push button", |ui| ui.add(Button::new((icon(), "Open")))),
        row("wide push button", |ui| {
            let wide = egui::vec2(140.0, 0.0);
            ui.add(Button::new((icon(), "Open")).min_size(wide))
        }),
        row("tool button", |ui| {
            ui.add(Button::new((icon(), "Open")).kind(ButtonKind::Tool))
        }),
        row("wide tool button", |ui| {
            let wide = egui::vec2(140.0, 0.0);
            let button = Button::new((icon(), "Open")).kind(ButtonKind::Tool);
            ui.add(button.min_size(wide))
        }),
        row("switch, off", |ui| {
            ui.add(Switch::new(&mut false).label("Wi-Fi"))
        }),
        row("switch, on", |ui| {
            ui.add(Switch::new(&mut true).label("Wi-Fi"))
        }),
        row("slider", |ui| ui.add(Slider::new(&mut 25.0, 0.0..=100.0))),
        row("slider with a label and marks", |ui| {
            let mut value = 25.0;
            let slider = Slider::new(&mut value, 0.0..=100.0).label("Volume");
            ui.add(slider.ticks([0.0, 10.0, 60.0], TickSide::Both))
        }),
        row("upright slider with a label", |ui| {
            let mut value = 25.0;
            let slider = Slider::new(&mut value, 0.0..=100.0).label("Volume");
            ui.add(slider.vertical())
        }),
        row("upright range slider with a label", |ui| {
            let (mut low, mut high) = (10.0, 30.0);
            let slider = RangeSlider::new(&mut low, &mut high, 0.0..=100.0).label("Between");
            ui.add(slider.vertical())
        }),
        row("range slider", |ui| {
            ui.add(RangeSlider::new(&mut 10.0, &mut 30.0, 0.0..=100.0).label("Between"))
        }),
        row("progress bar", |ui| {
            ui.add(ProgressBar::new(0.25).show_percentage())
        }),
        row("segments", |ui| {
            ui.add(SegmentedControl::new(&mut 0, ["Day", "A whole week"]))
        }),
        row("expander", |ui| {
            Expander::new("Details").show(ui, |_| ()).header_response
        }),
        row("group box", |ui| {
            group_box(ui, Some("Network"), |ui| {
                ui.set_min_size(egui::vec2(120.0, 20.0));
            })
            .response
        }),
        row("list row", |ui| {
            ui.with_layout(egui::Layout::top_down_justified(egui::Align::Min), |ui| {
                combo_box::row(ui, true, (icon(), "Banana"))
            })
            .inner
        }),
        row("drop-down", |ui| {
            ComboBox::from_id_salt("fruit")
                .show_index(ui, &mut 0, 2, |row| ["Apple", "Banana"][row])
        }),
        row("dialog", |ui| {
            let shown = Dialog::new(egui::Id::unique("copy")).title("Copy").show(
                ui.ctx(),
                |ui| ui.label("Copied"),
                |ui| buttons(ui, "Keep", "Undo"),
            );
            shown.unwrap().response
        }),
        #[cfg(feature = "tables")]
        row("table", |ui| table(ui, false)),
        #[cfg(feature = "tables")]
        row("table wider than its columns", |ui| table(ui, true)),
        row("check box", |ui| ui.add(CheckBox::new(&mut true, "Agree"))),
        row("radio button", |ui| ui.add(RadioButton::new(true, "One"))),
        row("menu item", |ui| in_a_menu(ui, Item::new("Open"))),
        row("menu item with a shortcut", |ui| {
            in_a_menu(ui, Item::new("Open").shortcut("Ctrl+O"))
        }),
    ]
}

/// A table of two columns, the first sorted, one row selected; as wide as the room where `wide`,
/// its columns then leaving room beside them.
#[cfg(feature = "tables")]
fn table(ui: &mut egui::Ui, wide: bool) -> egui::Response {
    use crate::table::{Sort, Table};
    use egui_extras::Column;
    ui.scope(|ui| {
        Table::new(ui).show(|builder, look| {
            let columns = [Column::exact(60.0), Column::exact(100.0)];
            let titles = [("Name", Some(Sort::Ascending)), ("Size", None)];
            look.columns(builder.auto_shrink(!wide), columns)
                .header(look.header_height(), |mut row| {
                    look.each_col(&mut row, 2, |row, i| {
                        if let Some(&(text, sorted)) = titles.get(i) {
                            let _ = look.title(row, text, sorted);
                        }
                    });
                })
                .body(|mut body| {
                    let drawn = look.body(&mut body);
                    body.row(look.row_height(), |row| {
                        let _ = drawn.row(row, true, |row| {
                            look.each_col(row, 2, |row, i| {
                                let text = ["Apple", "3"].get(i).copied();
                                row.col(|ui| {
                                    ui.label(text.unwrap_or_default());
                                });
                            });
                        });
                    });
                });
        });
    })
    .response
}

/// `item` across its `Ui`, as a menu's rows are laid.
fn in_a_menu(ui: &mut egui::Ui, item: Item<'_>) -> egui::Response {
    ui.with_layout(egui::Layout::top_down_justified(egui::Align::Min), |ui| {
        ui.add(item)
    })
    .inner
}

/// The widgets whose whole from left to right is its own mirror image under kde-breeze: a title
/// in the middle.
const EVEN: [&str; 1] = ["group box"];

#[test]
fn every_widget_is_mirrored_from_right_to_left() {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let mut wrong = Vec::new();
    for (name, add) in each() {
        let [ltr, rtl] = [Direction::Ltr, Direction::Rtl].map(|to| drawn(&theme, to, &*add));
        match is_mirrored(&ltr, &rtl) {
            Ok(moved) if moved == EVEN.contains(&name) => {
                wrong.push(format!("{name}: moved {moved}, {ltr:?}"));
            }
            Ok(_) => {}
            Err(error) => wrong.push(format!("{name}: {error}")),
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// K246: an icon and its text stand together in the middle of a button wider than they are, in
/// both directions, in a `Ui` that lays its widgets one under the other as in a row of them.
#[test]
fn a_wide_buttons_contents_stand_in_its_middle() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    for kind in [ButtonKind::Push, ButtonKind::Tool] {
        for direction in [Direction::Ltr, Direction::Rtl] {
            let button = move || {
                let button = Button::new((icon(), "Open")).kind(kind);
                button.min_size(egui::vec2(140.0, 0.0))
            };
            let under: Add = Box::new(move |ui| ui.add(button()));
            let beside: Add = Box::new(move |ui| ui.horizontal(|ui| ui.add(button())).inner);
            let mut seen = Vec::new();
            for add in [under, beside] {
                let (widget, parts) = drawn(&theme, direction, &*add);
                let content = |name: &str| name == "picture" || name == "text Open";
                let contents: Vec<_> = parts.iter().filter(|(name, _)| content(name)).collect();
                assert_eq!(contents.len(), 2, "{kind:?}, {direction:?}: {parts:?}");
                let whole = contents
                    .iter()
                    .fold(egui::Rect::NOTHING, |whole, (_, at)| whole | *at);
                let off = whole.center().x - widget.center().x;
                assert!(off.abs() < 1.01, "{kind:?}, {direction:?}: {off}");
                seen.push((widget.width(), whole.width()));
            }
            let (one, other) = (seen.first(), seen.last());
            let (one, other) = one.zip(other).ok_or("nothing drawn")?;
            assert!((one.0 - other.0).abs() < 0.01, "{kind:?}: {seen:?}");
            assert!((one.1 - other.1).abs() < 0.05, "{kind:?}: {seen:?}");
        }
    }
    Ok(())
}

/// A Latin text stays at the left of its field in both directions, right of the arrows from right
/// to left: a number field's and an editable drop-down's (K246: 22 and 23 from the left of the
/// letters' ink; the arrows' column ends there).
#[test]
fn a_fields_text_stays_at_the_left() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let number: Add = Box::new(|ui| ui.add(SpinBox::new(&mut 42.0, 0.0..=99.0).width(140.0)));
    let words: Add = Box::new(|ui| {
        ComboBox::from_id_salt("fruit")
            .width(140.0)
            .show_editable(ui, &mut "Apple".to_owned(), 1, |_| "Banana")
            .response
    });
    for (name, text, add) in [
        ("number field", "text 42", number),
        ("drop-down", "text Apple", words),
    ] {
        let [ltr, rtl] = [Direction::Ltr, Direction::Rtl].map(|to| drawn(&theme, to, &*add));
        let side = |(widget, parts): &Drawn| -> Result<([f32; 2], [f32; 2]), String> {
            let place = |found: &dyn Fn(&str) -> bool| {
                let part = parts.iter().find(|(name, _)| found(name));
                let (_, at) = part.ok_or(format!("{name}: {parts:?}"))?;
                Ok::<_, String>([at.left() - widget.left(), widget.right() - at.right()])
            };
            Ok((place(&|n| n == text)?, place(&|n| n == "mark")?))
        };
        let ((own, arrow), (words, mirrored)) = (side(&ltr)?, side(&rtl)?);
        assert!(own[0] < 10.0, "{name}: {own:?}");
        assert!(words[0] < words[1], "{name}: at the left, {words:?}");
        assert!((mirrored[0] - arrow[1]).abs() < 1.01, "{name}: {arrow:?}");
        // behind the column of the arrows, 20 wide and 2 from the frame's outer edge
        assert!((21.0..=23.0).contains(&words[0]), "{name}: {words:?}");
    }
    Ok(())
}

/// From right to left Right lowers a slider's value and Left raises it, a press at a place sets
/// the value that stands there, and a range slider's knobs go by the same.
#[test]
fn a_slider_steps_the_way_its_arrows_point() {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    for (direction, right) in [(Direction::Ltr, 1.0), (Direction::Rtl, -1.0)] {
        for (key, sign) in [
            (egui::Key::ArrowRight, right),
            (egui::Key::ArrowLeft, -right),
        ] {
            let ctx = installed_atlas(&atlas_of(&theme, |c| c.with_direction(direction)));
            let mut value = 50.0;
            let mut ends = (40.0, 60.0);
            let mut show = |input: egui::RawInput, on_range: bool| {
                let mut ids = None;
                let _ = pass(&ctx, input, |ui| {
                    let one = ui.add(Slider::new(&mut value, 0.0..=100.0));
                    let two = ui.add(RangeSlider::new(&mut ends.0, &mut ends.1, 0.0..=100.0));
                    ids = Some(if on_range {
                        (two.id.with("low"), two.rect)
                    } else {
                        (one.id, one.rect)
                    });
                });
                (ids.unwrap(), value, ends)
            };
            for on_range in [false, true] {
                let ((id, _), before, low) = show(idle(), on_range);
                ctx.memory_mut(|m| m.request_focus(id));
                let (_, after, moved) = show(pressed(key), on_range);
                let by = if on_range {
                    moved.0 - low.0
                } else {
                    after - before
                };
                assert!(by * sign > 0.0, "{direction:?}, {key:?}, {on_range}: {by}");
            }
            let ((_, rect), ..) = show(idle(), false);
            let near_left = egui::pos2(rect.left() + 0.25 * rect.width(), rect.center().y);
            let _ = show(pointer(near_left, true), false);
            let (_, value, _) = show(pointer(near_left, false), false);
            assert_eq!(value < 50.0, right > 0.0, "{direction:?}: {value}");
        }
    }
}
