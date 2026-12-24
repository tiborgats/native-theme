//! The drop-down of colours (`docs/todo_v0.8.3_correct-values-facts/kde-more.md` K133, K213,
//! K214).

use super::*;

use egui::Color32;
use native_theme_egui::native_theme::{ResolvedTheme, WidgetState};

use crate::combo_box::{self, Item};

/// The colours of the list after its text row: 26 reds.
fn red(row: usize) -> Color32 {
    Color32::from_rgb(u8::try_from(40 + row * 8).unwrap_or(u8::MAX), 0, 0)
}

/// `KColorCombo`'s kind of drop-down: a text row, then 26 colours, driven pass by pass on a
/// clock a quarter of a second on at each pass.
struct Colors {
    ctx: egui::Context,
    selected: usize,
    custom: Option<Color32>,
    first_enabled: bool,
    /// Texts in place of the colours.
    words: bool,
    time: f64,
    out: egui::FullOutput,
    combo: egui::Response,
}

impl Colors {
    fn of(preset: Preset, theme: egui::Theme) -> Self {
        let ctx = installed(&NtTheme::preset(preset));
        ctx.set_theme(theme);
        let (out, combo) = response(&ctx, idle(), |ui| ui.label(""));
        let mut colors = Self {
            ctx,
            selected: 3,
            custom: None,
            first_enabled: true,
            words: false,
            time: 1.0,
            out,
            combo,
        };
        colors.frame(idle());
        colors.frame(idle());
        colors
    }

    fn frame(&mut self, mut input: egui::RawInput) {
        self.time += 0.25;
        input.time = Some(self.time);
        let (selected, custom, enabled) = (&mut self.selected, self.custom, self.first_enabled);
        let words = self.words;
        let (out, combo) = response(&self.ctx, input, |ui| {
            ComboBox::from_id_salt("colors")
                .width(150.0)
                .show_index(ui, selected, 27, |row| match row {
                    0 => {
                        let item = Item::new("Custom").enabled(enabled);
                        match custom {
                            Some(color) => item.color(color),
                            None => item,
                        }
                    }
                    row if words => Item::new(format!("Row {row}")),
                    row => Item::from(red(row)),
                })
        });
        self.out = out;
        self.combo = combo;
    }

    fn press(&mut self, key: egui::Key) {
        self.frame(egui::RawInput {
            events: vec![egui::Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
            ..idle()
        });
        self.frame(idle());
        self.frame(idle());
    }

    fn open(&mut self) {
        self.ctx.memory_mut(|m| m.request_focus(self.combo.id));
        self.frame(idle());
        // Space, egui's click on the focused drop-down, opens it whatever the theme's keys
        self.press(egui::Key::Space);
        self.frame(idle());
    }

    /// The box of the list's row of `color`.
    fn swatch(&self, color: Color32) -> Result<egui::Rect, String> {
        rects(&self.out)
            .into_iter()
            .find(|s| s.fill == color && s.rect.top() > self.combo.rect.bottom())
            .map(|s| s.rect)
            .ok_or(format!("no row of {color:?}"))
    }

    /// The fills and lines of the highlight round the row whose box is `at`.
    fn under(&self, at: egui::Rect) -> Vec<(egui::Rect, Color32, egui::Stroke)> {
        rects(&self.out)
            .into_iter()
            .filter(|s| {
                s.rect != at
                    && s.rect.contains_rect(at.shrink(1.0))
                    && s.rect.height() < at.height() + 6.0
                    && (s.fill.a() > 0 || s.stroke.color.a() > 0)
            })
            .map(|s| (s.rect, s.fill, s.stroke))
            .collect()
    }

    fn resolved(&self) -> Result<ResolvedTheme, String> {
        let atlas = ThemeAtlas::from_ctx(&self.ctx).ok_or("no atlas")?;
        atlas.resolved(&self.ctx).cloned().ok_or("no theme".into())
    }
}

/// The highlight's fill and line's colour of `list.highlight` at `state`.
fn look(r: &ResolvedTheme, state: WidgetState) -> Result<(Color32, Color32), String> {
    let part = r.list.highlight(state);
    let fill = native_theme_egui::fill_of(&part, "fill")
        .map_err(|e| format!("{e:?}"))?
        .ok_or("no fill")?;
    let line = crate::reads::stroke_color_of(&part).ok_or("no line")?;
    let line = native_theme_egui::stroke_color_over(&part, line, Some(fill));
    Ok((fill, line))
}

#[test]
fn the_field_shows_the_colour_in_the_labels_room() -> TestResult {
    let colors = Colors::of(Preset::KdeBreeze, egui::Theme::Light);
    let field = colors.combo.rect;
    let place = rects(&colors.out)
        .into_iter()
        .find(|s| s.fill == red(3))
        .ok_or("no box")?;
    // K133, from the box Breeze draws inside its shadow's pixel: 6 in on three sides, 20 before
    // the line at the arrow's, 1 px into its column
    let want = egui::Rect::from_min_max(
        egui::pos2(field.left() + 6.0, field.top() + 6.0),
        egui::pos2(field.right() - 20.0, field.bottom() - 6.0),
    );
    assert!(
        (place.rect.min - want.min).length() < 0.1 && (place.rect.max - want.max).length() < 0.1,
        "{:?}, not {want:?} in {field:?}",
        place.rect
    );
    assert_eq!(place.corner_radius, egui::CornerRadius::same(2));
    Ok(())
}

/// From right to left the box is mirrored with its arrow.
#[test]
fn from_right_to_left_the_colour_stays_in_the_labels_room() -> TestResult {
    use native_theme_egui::native_theme::Direction;
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let mut places = Vec::new();
    for direction in [Direction::Ltr, Direction::Rtl] {
        let ctx = installed_atlas(&atlas_of(&theme, |c| c.with_direction(direction)));
        let (mut out, mut field) = (egui::FullOutput::default(), egui::Rect::NOTHING);
        for _ in 0..2 {
            let mut selected = 3;
            let (shown, combo) = response(&ctx, idle(), |ui| {
                ComboBox::from_id_salt("colors").width(150.0).show_index(
                    ui,
                    &mut selected,
                    27,
                    |row| Item::from(red(row)),
                )
            });
            (out, field) = (shown, combo.rect);
        }
        let place = rects(&out)
            .into_iter()
            .find(|s| s.fill == red(3))
            .ok_or("no box")?
            .rect;
        assert!(field.contains_rect(place), "{place:?} in {field:?}");
        let sides = [place.left() - field.left(), field.right() - place.right()];
        places.push((sides, place.y_range()));
    }
    let [([left, right], down), (mirrored, down_too)] = places[..] else {
        return Err("two directions".into());
    };
    assert!(right > left + 1.0, "the arrow's side: {left}, {right}");
    let off = |a: f32, b: f32| (a - b).abs() > 1e-3;
    assert!(!off(mirrored[0], right) && !off(mirrored[1], left));
    assert_eq!(down, down_too);
    Ok(())
}

#[test]
fn the_list_is_thirteen_rows_of_24_high() -> TestResult {
    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        let mut colors = Colors::of(Preset::KdeBreeze, theme);
        colors.open();
        let (first, next) = (colors.swatch(red(3))?, colors.swatch(red(4))?);
        assert!((next.top() - first.top() - 24.0).abs() < 0.1, "{theme:?}");
        assert!((first.height() - 18.0).abs() < 0.1, "{first:?}");
        let shown = flat_clips(&colors.out, red(3)).ok_or("no clip")?;
        assert!((shown.height() - 312.0).abs() < 0.1, "{theme:?}: {shown:?}");
    }
    Ok(())
}

/// The clip rectangle of the list's shape filled in `color`.
fn flat_clips(out: &egui::FullOutput, color: Color32) -> Option<egui::Rect> {
    out.shapes
        .iter()
        .filter(|clipped| matches!(&clipped.shape, egui::Shape::Rect(r) if r.fill == color))
        .map(|clipped| clipped.clip_rect)
        .next_back()
}

#[test]
fn a_rows_highlight_has_the_lists_four_looks() -> TestResult {
    let (selected, hover) = (WidgetState::SELECTED, WidgetState::HOVER);
    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        let mut colors = Colors::of(Preset::KdeBreeze, theme);
        let r = colors.resolved()?;
        let check = |colors: &Colors, row: usize, state: WidgetState| -> TestResult {
            let at = colors.swatch(red(row))?;
            let under = colors.under(at);
            let case = format!("{theme:?}, row {row} at {state:?}: {under:?}");
            if state == WidgetState::NONE {
                assert!(under.is_empty(), "{case}");
                return Ok(());
            }
            let (fill, line) = look(&r, state)?;
            // 2, 1, 2, 1 inside the row, whose box is 3 inside it
            let want = egui::Rect::from_min_max(
                egui::pos2(at.left() - 1.0, at.top() - 2.0),
                egui::pos2(at.right() + 1.0, at.bottom() + 2.0),
            );
            assert!(under.iter().any(|(_, f, _)| *f == fill), "{case}, {fill:?}");
            assert!(
                under.iter().any(|(rect, f, s)| {
                    // an opaque line in the fill's own colour is one shape with it
                    let drawn = if s.is_empty() { *f } else { s.color };
                    drawn == line && (rect.min - want.min).length() < 0.6
                }),
                "{case}, {line:?} on {want:?}"
            );
            Ok(())
        };
        colors.open();
        check(&colors, 3, selected)?;
        check(&colors, 4, WidgetState::NONE)?;
        // the pointer makes its row the current one
        let five = colors.swatch(red(5))?.center();
        colors.frame(moved(five));
        colors.frame(idle());
        check(&colors, 5, selected | hover)?;
        check(&colors, 3, WidgetState::NONE)?;
        // a key moves the current row away from the pointer's
        colors.press(egui::Key::ArrowDown);
        check(&colors, 6, selected)?;
        check(&colors, 5, hover)?;
        // held on the current row
        let six = colors.swatch(red(6))?.center();
        colors.frame(moved(six));
        colors.frame(pointer(six, true));
        colors.frame(idle());
        check(&colors, 6, selected | hover | WidgetState::PRESSED)?;
        colors.frame(pointer(six, false));
        colors.frame(idle());
        assert_eq!(colors.selected, 6);
    }
    Ok(())
}

/// The list's text `words`: where its line starts, and its colour.
fn text(out: &egui::FullOutput, words: &str) -> Result<(egui::Pos2, Color32), String> {
    flat(&out.shapes)
        .into_iter()
        .filter_map(|shape| match shape {
            egui::Shape::Text(text) if text.galley.text() == words => Some((
                text.pos,
                text.override_text_color.unwrap_or(text.fallback_color),
            )),
            _ => None,
        })
        .next_back()
        .ok_or(format!("no text {words}"))
}

#[test]
fn a_text_row_stands_at_its_left_and_is_the_lists() -> TestResult {
    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        let mut colors = Colors::of(Preset::KdeBreeze, theme);
        let r = colors.resolved()?;
        let ink = |state: WidgetState| {
            crate::reads::text_color_of(&r.list.item_label(state)).ok_or("no colour")
        };
        colors.open();
        let first = colors.swatch(red(1))?;
        let (at, color) = text(&colors.out, "Custom")?;
        // 4 from the row's left and top, the row 24 above the next, whose box is 3 inside it: the
        // baseline of its line of 18, Noto Sans's, 14 below its top (K173, K214)
        assert!((at.x - first.left() - 1.0).abs() < 0.6, "{at:?}");
        let row = rows::row_of(&painted_text(&colors.out, "Custom")?, 1.0);
        assert_eq!(row, first.top() - 24.0 + 1.0 + 14.0, "{theme:?}");
        assert_eq!(color, ink(WidgetState::NONE)?, "{theme:?}");
        colors.press(egui::Key::Home);
        let (_, color) = text(&colors.out, "Custom")?;
        assert_eq!(color, ink(WidgetState::SELECTED)?, "{theme:?}, current");
        // over a colour: white up to 128, black from 129
        for (v, want) in [(128, Color32::WHITE), (129, Color32::BLACK)] {
            colors.custom = Some(Color32::from_rgb(v, 0, v));
            colors.frame(idle());
            let (_, color) = text(&colors.out, "Custom")?;
            assert_eq!(color, want, "{theme:?}, over {v}");
            let _ = colors.swatch(Color32::from_rgb(v, 0, v))?;
        }
    }
    Ok(())
}

#[test]
fn the_text_row_is_chosen_like_any_and_shown_by_its_colour() -> TestResult {
    let mut colors = Colors::of(Preset::KdeBreeze, egui::Theme::Light);
    colors.open();
    colors.press(egui::Key::Home);
    colors.press(egui::Key::Enter);
    assert_eq!(colors.selected, 0);
    let _ = text(&colors.out, "Custom")?;
    colors.custom = Some(Color32::from_rgb(1, 2, 3));
    colors.frame(idle());
    assert!(
        text(&colors.out, "Custom").is_err(),
        "the field shows the colour"
    );
    assert!(
        rects(&colors.out)
            .iter()
            .any(|s| s.fill == Color32::from_rgb(1, 2, 3))
    );
    Ok(())
}

#[test]
fn a_disabled_row_is_never_the_current_one() -> TestResult {
    let mut colors = Colors::of(Preset::KdeBreeze, egui::Theme::Light);
    colors.first_enabled = false;
    colors.open();
    colors.press(egui::Key::Home);
    let first = colors.swatch(red(1))?;
    assert!(!colors.under(first).is_empty(), "Home goes past it");
    let r = colors.resolved()?;
    let want = crate::reads::text_color_of(&r.list.item_label(WidgetState::DISABLED));
    let (at, color) = text(&colors.out, "Custom")?;
    assert_eq!(Some(color), want);
    colors.frame(moved(at + egui::vec2(4.0, 6.0)));
    colors.frame(idle());
    assert!(
        !colors.under(colors.swatch(red(1))?).is_empty(),
        "the pointer does not take it there"
    );
    Ok(())
}

#[test]
fn a_colour_in_no_row_is_shown() {
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    let teal = Color32::from_rgb(0, 128, 128);
    let (out, _) = response(&ctx, idle(), |ui| {
        ComboBox::from_id_salt("colors")
            .selected_color(teal)
            .show_ui(ui, |ui| combo_box::color_row(ui, false, red(1)))
            .response
    });
    assert!(rects(&out).iter().any(|s| s.fill == teal));
}

/// Where the theme states no swatch the rows are the drop-down's own, the box in their content's
/// room.
#[test]
fn without_a_swatch_the_rows_are_the_drop_downs() -> TestResult {
    let mut colors = Colors::of(Preset::Windows11, egui::Theme::Light);
    let r = colors.resolved()?;
    assert!(r.combo_box.swatch.is_none(), "the case");
    colors.open();
    let pitch = colors.swatch(red(4))?.top() - colors.swatch(red(3))?.top();
    assert!(
        rects(&colors.out)
            .iter()
            .any(|s| s.fill == red(4) && s.corner_radius == egui::CornerRadius::ZERO)
    );
    let mut texts = Colors::of(Preset::Windows11, egui::Theme::Light);
    texts.words = true;
    texts.open();
    let (third, _) = text(&texts.out, "Row 3")?;
    let (fourth, _) = text(&texts.out, "Row 4")?;
    assert!(
        (pitch - (fourth.y - third.y)).abs() < 0.1,
        "{pitch} in a list of colours, {} in one of texts",
        fourth.y - third.y
    );
    Ok(())
}
