//! The text beside a progress bar's groove ([`ProgressBar::show_percentage`]), K237.

use super::*;

use native_theme_egui::native_theme::{Direction, WidgetState};

/// The bar Qt was measured with.
const WIDTH: f32 = 280.0;

fn forty(ui: &mut egui::Ui) -> egui::Response {
    ui.add(ProgressBar::new(0.4).desired_width(WIDTH).show_percentage())
}

/// kde-breeze read in `direction`, its bars filled in magenta.
fn kde(direction: Direction) -> egui::Context {
    let patch = "[[widgets.progress_bar.rules]]\nstates = []\nfill.fill = \"#ff00ff\"\n";
    let theme = patched_theme(Preset::KdeBreeze, patch);
    installed_atlas(&atlas_of(&theme, |ctx| ctx.with_direction(direction)))
}

/// A part's left and right from the bar's left edge.
fn place(r: &egui::Response, name: &str) -> Result<(f32, f32), String> {
    let parts = Parts::of(r).ok_or("no parts")?;
    let rect = parts.get(name).ok_or(format!("no {name}"))?;
    Ok((rect.left() - r.rect.left(), rect.right() - r.rect.left()))
}

/// The text is centred in a box as wide as "100%", 2 before the bar's end, the groove ends 4
/// before that box, and the bar is as wide as without its text; from right to left it is the
/// same mirrored, the filled part with it.
#[test]
fn kde_percentage_stands_at_the_bars_end() -> TestResult {
    for (direction, rtl) in [(Direction::Ltr, false), (Direction::Rtl, true)] {
        let ctx = kde(direction);
        let (out, r) = response(&ctx, at(1.0), forty);
        assert_eq!(r.rect.width(), WIDTH, "{direction:?}");
        let mirrored = |(left, right): (f32, f32)| {
            if rtl {
                (WIDTH - right, WIDTH - left)
            } else {
                (left, right)
            }
        };
        let (left, right) = mirrored(place(&r, "label")?);
        assert_eq!(right, WIDTH - 2.0, "{direction:?}");
        assert_eq!((right - left).fract(), 0.0, "{direction:?}");
        let groove = mirrored(place(&r, "groove")?);
        assert_eq!(groove, (0.0, left - 4.0), "{direction:?}");
        let fill = mirrored(place(&r, "fill")?);
        assert_eq!(fill.0, 0.0, "{direction:?}");
        assert!((fill.1 - 0.4 * groove.1).abs() < 0.01, "{direction:?}");

        let text = painted_text(&out, "40%")?;
        let middle = text.pos.x + 0.5 * text.galley.size().x - r.rect.left();
        let (middle, _) = mirrored((middle, middle));
        assert!((middle - 0.5 * (left + right)).abs() < 0.01, "{middle}");
        let full = ctx.fonts_mut(|fonts| {
            let font = text.galley.job.sections[0].format.font_id.clone();
            fonts
                .layout_no_wrap("100%".into(), font, egui::Color32::BLACK)
                .size()
                .x
        });
        assert_eq!(right - left, full.ceil());

        let drawn = rects(&out)
            .into_iter()
            .filter(|s| s.fill == egui::Color32::from_rgb(255, 0, 255))
            .map(|s| s.rect.x_range())
            .collect::<Vec<_>>();
        let parts = Parts::of(&r).ok_or("no parts")?;
        // on the pixels egui lays a box on, ending under its line where the line's alignment
        // puts it (kde-more.md K215), from the line's centre at its stated inset (probe FP)
        let fill = light(&patched_theme(Preset::KdeBreeze, ""))
            .progress_bar
            .fill(WidgetState::NONE);
        let width = native_theme_egui::stroke_width_of(&fill).ok_or("no fill line")?;
        let inset = crate::indicator::fill_end(
            width,
            crate::indicator::under_line(&fill),
            crate::indicator::line_centre(&fill, width),
        );
        let filled = {
            use egui::emath::GuiRounding as _;
            let rect = parts.get("fill").ok_or("no fill")?;
            rect.round_to_pixels(ctx.pixels_per_point()).shrink(inset)
        };
        assert_eq!(drawn, [filled.x_range()], "{direction:?}");
    }
    Ok(())
}

/// A text longer than "100%" takes its own width from the groove; the bar keeps its own.
#[test]
fn a_longer_text_takes_its_room_from_the_groove() -> TestResult {
    let ctx = kde(Direction::Ltr);
    let (out, r) = response(&ctx, at(1.0), |ui| {
        ui.add(
            ProgressBar::new(0.4)
                .desired_width(WIDTH)
                .text("40% of 12 files"),
        )
    });
    let wide = painted_text(&out, "40% of 12 files")?
        .galley
        .size()
        .x
        .ceil();
    let (left, right) = place(&r, "label")?;
    assert_eq!((left, right), (WIDTH - 2.0 - wide, WIDTH - 2.0));
    assert_eq!(place(&r, "groove")?, (0.0, left - 4.0));
    Ok(())
}

/// The percentage is cut, not rounded, so that 100% is said only at the end.
#[test]
fn the_percentage_is_cut() -> TestResult {
    let ctx = kde(Direction::Ltr);
    for (progress, words) in [(0.0, "0%"), (0.406, "40%"), (0.999, "99%"), (1.5, "100%")] {
        let (out, _) = response(&ctx, at(1.0), |ui| {
            ui.add(ProgressBar::new(progress).show_percentage())
        });
        painted_text(&out, words)?;
    }
    Ok(())
}

/// The text is in `progress_bar.label`'s colour, a disabled bar's in the disabled one.
#[test]
fn the_text_is_in_the_stated_colour() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let ctx = installed(&theme);
    let r = theme.resolve(&ThemeContext::light());
    for (enabled, state) in [(true, WidgetState::NONE), (false, WidgetState::DISABLED)] {
        let (out, _) = response(&ctx, at(1.0), |ui| ui.add_enabled_ui(enabled, forty).inner);
        let text = painted_text(&out, "40%")?;
        let want = native_theme_egui::text_color_of(&r.progress_bar.label(state));
        assert_eq!(Some(text.galley.job.sections[0].format.color), want);
        assert_eq!(text.opacity_factor, 1.0, "faded besides");
    }
    Ok(())
}

/// A bar without a text, and a busy one, take the whole length.
#[test]
fn a_bar_without_its_text_keeps_the_whole_length() -> TestResult {
    let ctx = kde(Direction::Ltr);
    let busy =
        |ui: &mut egui::Ui| ui.add(ProgressBar::busy().desired_width(WIDTH).show_percentage());
    let (out, r) = response(&ctx, at(1.0), busy);
    assert!(painted_text(&out, "0%").is_err());
    assert_eq!(place(&r, "fill")?, (0.0, WIDTH));
    let (_, r) = response(&ctx, at(1.0), |ui| {
        ui.add(ProgressBar::new(1.0).desired_width(WIDTH))
    });
    assert_eq!(place(&r, "fill")?, (0.0, WIDTH));
    let parts = Parts::of(&r).ok_or("no parts")?;
    assert!(parts.get("label").is_none());
    Ok(())
}

/// Where the theme states no place for the text it is egui's own, over a bar of the whole
/// length.
#[test]
fn an_unstated_place_is_eguis_own() -> TestResult {
    let ctx = installed(&NtTheme::preset(Preset::Material3));
    let (out, r) = response(&ctx, at(1.0), forty);
    let text = painted_text(&out, "40%")?;
    assert!(r.rect.contains(text.pos) || text.pos.x >= r.rect.left());
    let (left, right) = place(&r, "fill")?;
    assert!((left, right) == (0.0, 0.4 * WIDTH), "{left} {right}");
    Ok(())
}

/// K237's box is the theme's `progress_bar.label_layout`, not its distances alone: adwaita with
/// `label_gap` 4 stated by a patch keeps egui's own text over a groove of the whole length; with
/// `q_progress_bar` stated too, the groove ends before the text's box.
#[test]
fn the_text_takes_its_box_where_the_theme_states_the_layout() -> TestResult {
    for stated in [false, true] {
        let layout = if stated {
            "label_layout = \"q_progress_bar\"\n"
        } else {
            ""
        };
        let toml = format!("[widgets.progress_bar]\nlabel_gap = 4.0\n{layout}");
        let ctx = installed(&patched_theme(Preset::Adwaita, &toml));
        let (out, r) = response(&ctx, at(1.0), forty);
        let text = painted_text(&out, "40%")?;
        let (left, right) = place(&r, "fill")?;
        let whole = (left, right) == (0.0, 0.4 * WIDTH);
        assert_eq!(
            whole, !stated,
            "stated {stated}: the fill {left} to {right}"
        );
        let beside = text.pos.x >= r.rect.left() + 0.4 * WIDTH;
        assert_eq!(
            beside, stated,
            "stated {stated}: the text at {:?}",
            text.pos
        );
    }
    Ok(())
}

/// The text stands above the groove, the stated gap between them, from the bar's start, and the
/// groove keeps the bar's whole length and its own height; from right to left the text ends at
/// the bar's right end. Without the layout's reader egui writes the text over the bar.
#[test]
fn the_text_stands_above_the_groove_where_the_theme_says_so() -> TestResult {
    let toml = "[widgets.progress_bar]\nlabel_layout = \"gtk_progress_bar\"\nlabel_gap = 6.0\n\
                label_end_inset = 9.0\n";
    let theme = patched_theme(Preset::Adwaita, toml);
    for (direction, rtl) in [(Direction::Ltr, false), (Direction::Rtl, true)] {
        let ctx = installed_atlas(&atlas_of(&theme, |ctx| ctx.with_direction(direction)));
        let bare = |ui: &mut egui::Ui| ui.add(ProgressBar::new(0.4).desired_width(WIDTH));
        let (_, r) = response(&ctx, at(0.5), bare);
        let high = r.rect.height();
        let (out, r) = response(&ctx, at(1.0), forty);
        assert_eq!(r.rect.width(), WIDTH, "{direction:?}");
        let parts = Parts::of(&r).ok_or("no parts")?;
        let groove = parts.get("groove").ok_or("no groove")?;
        let label = parts.get("label").ok_or("no label")?;
        assert_eq!(groove.x_range(), r.rect.x_range(), "{direction:?}");
        assert!((groove.height() - high).abs() < 0.01, "{groove:?}, {high}");
        assert!((groove.bottom() - r.rect.bottom()).abs() < 0.01);
        assert!((groove.top() - label.bottom() - 6.0).abs() < 0.01);
        assert_eq!(label.top(), r.rect.top(), "{direction:?}");
        let text = painted_text(&out, "40%")?;
        let (left, right) = (text.pos.x, text.pos.x + text.galley.size().x);
        let apart = if rtl {
            right - r.rect.right()
        } else {
            left - r.rect.left()
        };
        assert!(apart.abs() < 1.0, "{direction:?}: {apart}");
        assert!(text.pos.y + text.galley.size().y < groove.top() + 1.0);
    }
    Ok(())
}

/// The text's baseline is on the row Qt puts it on, from the bar's middle, at three sizes of the
/// system's font, and on GTK's from the middle of its box over the groove (gnome-rows.md GN-44).
#[test]
fn the_text_is_on_the_stated_row() -> TestResult {
    let middle = |_: &Resolved, r: &egui::Response| {
        let label = Parts::of(r).and_then(|parts| parts.get("label"));
        label.unwrap_or(r.rect).center().y
    };
    rows::on_the_row(
        |r| r.progress_bar.label(WidgetState::NONE),
        "40%",
        forty,
        middle,
    )
}
