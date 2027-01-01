//! Where a centred label starts across its box (kde-more.md K325, K350): where the theme states
//! `typography.text_metrics` `QtFontMetrics`, where KDE's Qt starts the pen of a text it
//! centres, on the text's advance (`native_theme::fonts::qt_centred_pen_x`); else where egui
//! centres its own width.

use super::*;

use crate::button::Button;
use crate::tab::label_on_row;

mod unfilled;

/// The context, the output and the response of the third pass of `add` under `theme` at `ppp`
/// pixels per point.
fn shown(
    theme: &NtTheme,
    ppp: f32,
    mut add: impl FnMut(&mut egui::Ui) -> egui::Response,
) -> (egui::Context, egui::FullOutput, egui::Response) {
    let ctx = installed_still(theme);
    ctx.set_pixels_per_point(ppp);
    let _ = response(&ctx, at(1.0), &mut add);
    let _ = response(&ctx, at(1.1), &mut add);
    let (out, r) = response(&ctx, at(1.2), &mut add);
    (ctx, out, r)
}

/// Where KDE's Qt starts the pen of the text `shown` paints, centred across `room`: the core's
/// `qt_centred_pen_x` on its advance in its font as the core gives it.
fn qt_pen(
    ctx: &egui::Context,
    shown: &egui::epaint::TextShape,
    room: egui::Rect,
) -> Result<f32, String> {
    let section = shown.galley.job.sections.first().ok_or("no section")?;
    let font = &section.format.font_id;
    let defs = native_theme_egui::fonts::family_definitions(ctx, &font.family)
        .ok_or("no face for the label's family")?;
    let advance = native_theme_egui::fonts::advance_units(&defs, font, shown.galley.text())
        .ok_or("the core reaches the face")?;
    Ok(native_theme_egui::native_theme::fonts::qt_centred_pen_x(
        room.left(),
        room.width(),
        advance,
    ))
}

/// A push button's label without an icon and a tab's start where KDE's Qt starts the pen of a
/// text it centres across the widget's box, on its advance (K325, K350), where the theme states
/// `typography.text_metrics` `qt_font_metrics` (adwaita patched to state it); under adwaita,
/// which states none, their middle is the box's, as egui centres its own width. At scales 1 and
/// 1.25; somewhere the two places differ, so that the old place fails.
#[test]
fn a_centred_label_starts_at_qts_pen() -> TestResult {
    let mut moved = 0;
    for stated in [false, true] {
        let metrics = if stated {
            "[typography]\ntext_metrics = \"qt_font_metrics\"\n"
        } else {
            "[typography]\n"
        };
        let theme = patched_theme(Preset::Adwaita, metrics);
        for ppp in [1.0, 1.25] {
            for words in ["Apply", "Ok", "Settings"] {
                let button = |ui: &mut egui::Ui| ui.add(Button::new(words));
                // a tab as an application lays one, as wide as its label and padding, which
                // egui centres its label in (a wider egui button lays its label at the start)
                let tab = |ui: &mut egui::Ui| {
                    ui.native_scope(Role::Tab, RoleVariant::Normal, |ui| {
                        label_on_row(ui, false, |ui| ui.add(egui::Button::new(words)))
                    })
                    .inner
                };
                let drawn = [
                    ("button", shown(&theme, ppp, button)),
                    ("tab", shown(&theme, ppp, tab)),
                ];
                for (kind, (ctx, out, r)) in drawn {
                    let case = format!("{kind} {words:?}, stated {stated}, at {ppp}");
                    let text = painted_text(&out, words)?;
                    let room = r.rect;
                    let own = room.center().x - 0.5 * text.galley.size().x;
                    let qt = qt_pen(&ctx, &text, room).map_err(|e| format!("{case}: {e}"))?;
                    let want = if stated { qt } else { own };
                    assert!(
                        (text.pos.x - want).abs() <= 1.0 / 64.0,
                        "{case}: at {}, want {want} (egui's {own}, Qt's {qt})",
                        text.pos.x
                    );
                    moved += usize::from(stated && (qt - own).abs() > 1.0 / 64.0);
                }
            }
        }
    }
    assert!(
        moved > 0,
        "Qt's pen and egui's centring agree everywhere: this proves nothing"
    );
    Ok(())
}

/// The one image a pass painted, a `RECT` with a texture.
fn painted_image(out: &egui::FullOutput) -> Result<egui::Rect, String> {
    let images = flat(&out.shapes)
        .into_iter()
        .filter_map(|s| match s {
            egui::Shape::Rect(shape) if shape.brush.is_some() => Some(shape.rect),
            _ => None,
        })
        .collect::<Vec<_>>();
    match images.as_slice() {
        [image] => Ok(*image),
        _ => Err(format!("{} images painted", images.len())),
    }
}

/// The `icon_spacing` of `role`'s scope under the theme installed in `ctx`.
fn scoped_gap(ctx: &egui::Context, role: Role) -> f32 {
    let mut gap = f32::NAN;
    let _ = pass(ctx, at(0.5), |ui| {
        gap = ui
            .native_scope(role, RoleVariant::Normal, |ui| ui.spacing().icon_spacing)
            .inner;
    });
    gap
}

/// K350: under kde-breeze, which states `typography.text_metrics` `QtFontMetrics`, a push
/// button's 16 px icon and its text beside it lie where KDE's Qt lays them
/// (`qt_push_button_with_icon_x`), and a tool button's, where the theme fills it at rest (patched
/// in: K350 measured a tool button not raised on hover alone), where Qt lays a tool button's
/// (`qt_tool_button_with_icon_x`): the icon on the device pixel `floor(s × x + 0.5)`, the pen at
/// Qt's, from the response's left edge, the gap the button's scope's `icon_spacing`. At K350's
/// scales and buttons 80 to 83 and 100 wide; somewhere the places differ from egui's centring of
/// the icon, the gap and the text's width, so that the old places fail.
#[test]
fn an_icon_and_its_text_lie_at_qts_places() -> TestResult {
    let sized = egui::load::SizedTexture::new(egui::TextureId::User(3), [16.0, 16.0]);
    let icon = || egui::Image::from_texture(sized).alt_text("Open");
    let filled = "[[widgets.toolbar.rules]]\nstates = []\nbutton.fill = \"#3070b0\"\n";
    let mut moved = 0;
    for tool in [false, true] {
        let theme = if tool {
            patched_theme(Preset::KdeBreeze, filled)
        } else {
            NtTheme::preset(Preset::KdeBreeze)
        };
        let (kind, role) = if tool {
            (ButtonKind::Tool, Role::Toolbar)
        } else {
            (ButtonKind::Push, Role::Button)
        };
        for ppp in [1.0, 1.25, 1.5, 2.0] {
            for width in [80.0, 81.0, 82.0, 83.0, 100.0] {
                for words in ["Apply", "Ok", "Settings"] {
                    let button = |ui: &mut egui::Ui| {
                        let button = Button::new((icon(), words))
                            .kind(kind)
                            .min_size(egui::vec2(width, 0.0));
                        ui.add(button)
                    };
                    let (ctx, out, r) = shown(&theme, ppp, button);
                    let case = format!("tool {tool}, {words:?} in {width} at {ppp}");
                    let gap = scoped_gap(&ctx, role);
                    let text = painted_text(&out, words)?;
                    let image = painted_image(&out).map_err(|e| format!("{case}: {e}"))?;
                    let section = text.galley.job.sections.first().ok_or("no section")?;
                    let font = &section.format.font_id;
                    let defs = native_theme_egui::fonts::family_definitions(&ctx, &font.family)
                        .ok_or("no face for the label's family")?;
                    let natural = native_theme_egui::fonts::natural_width(&defs, font, words, ppp)
                        .ok_or(format!("{case}: no natural width"))?
                        as u32;
                    let room = r.rect;
                    // the 16 px icon given, not its painted width a few ulps off
                    let (icon_x, pen) = if tool {
                        native_theme_egui::native_theme::fonts::qt_tool_button_with_icon_x(
                            room.width(),
                            16.0,
                            gap,
                            natural,
                        )
                    } else {
                        let advance = native_theme_egui::fonts::advance_units(&defs, font, words)
                            .ok_or(format!("{case}: no advance"))?;
                        native_theme_egui::native_theme::fonts::qt_push_button_with_icon_x(
                            room.width(),
                            16.0,
                            gap,
                            natural,
                            advance,
                        )
                    };
                    let icon_left = ((room.left() + icon_x) * ppp + 0.5).floor() / ppp;
                    assert!(
                        (image.left() - icon_left).abs() <= 1e-3,
                        "{case}: the icon at {}, want {icon_left} ({room:?}, gap {gap}, natural \
                         {natural}, icon x {icon_x}, pen {pen}, the text at {})",
                        image.left(),
                        text.pos.x
                    );
                    assert!(
                        (text.pos.x - (room.left() + pen)).abs() <= 1.0 / 64.0,
                        "{case}: the pen at {}, want {} ({room:?}, gap {gap})",
                        text.pos.x,
                        room.left() + pen
                    );
                    let content = image.width() + gap + text.galley.size().x;
                    let own = room.center().x - 0.5 * content;
                    moved += usize::from((image.left() - own).abs() > 1.0 / 64.0);
                }
            }
        }
    }
    assert!(
        moved > 0,
        "Qt's places and egui's centring agree everywhere: this proves nothing"
    );
    Ok(())
}

/// Review AS MINOR 2, K350: where Qt's places were not measured an icon and its text keep egui's,
/// the icon, the gap and the text's width centred across the button: under kde-breeze a tool
/// button the theme does not fill at rest (the bundled one, raised on hover alone), and right to
/// left a push button and a filled tool button. Somewhere Qt's places differ from egui's, so a
/// button laid at Qt's there fails.
#[test]
fn an_icon_and_its_text_keep_eguis_places_where_qts_were_not_measured() -> TestResult {
    use native_theme_egui::native_theme::{Direction, MotionPreference};
    let sized = egui::load::SizedTexture::new(egui::TextureId::User(3), [16.0, 16.0]);
    let icon = || egui::Image::from_texture(sized).alt_text("Open");
    let filled = "[[widgets.toolbar.rules]]\nstates = []\nbutton.fill = \"#3070b0\"\n";
    let mut apart = 0;
    for (tool, fill, direction) in [
        (true, false, Direction::Ltr),
        (false, false, Direction::Rtl),
        (true, true, Direction::Rtl),
    ] {
        let theme = if fill {
            patched_theme(Preset::KdeBreeze, filled)
        } else {
            NtTheme::preset(Preset::KdeBreeze)
        };
        let (kind, role) = if tool {
            (ButtonKind::Tool, Role::Toolbar)
        } else {
            (ButtonKind::Push, Role::Button)
        };
        for ppp in [1.0, 1.25, 1.5, 2.0] {
            for width in [80.0, 81.0, 82.0, 83.0, 100.0] {
                for words in ["Apply", "Ok", "Settings"] {
                    let mut button = |ui: &mut egui::Ui| {
                        let button = Button::new((icon(), words))
                            .kind(kind)
                            .min_size(egui::vec2(width, 0.0));
                        ui.add(button)
                    };
                    let ctx = installed_atlas(&atlas_of(&theme, |c| {
                        c.with_motion(MotionPreference::Reduced)
                            .with_direction(direction)
                    }));
                    ctx.set_pixels_per_point(ppp);
                    let _ = response(&ctx, at(1.0), &mut button);
                    let _ = response(&ctx, at(1.1), &mut button);
                    let (out, r) = response(&ctx, at(1.2), &mut button);
                    let case = format!(
                        "tool {tool} filled {fill} {direction:?}, {words:?} in \
                                        {width} at {ppp}"
                    );
                    let gap = scoped_gap(&ctx, role);
                    let text = painted_text(&out, words)?;
                    let image = painted_image(&out).map_err(|e| format!("{case}: {e}"))?;
                    let room = r.rect;
                    let content = image.width() + gap + text.galley.size().x;
                    let own = room.center().x - 0.5 * content;
                    // right to left the icon after the text, the whole mirrored
                    let rtl = direction == Direction::Rtl;
                    let (own_icon, own_pen) = if rtl {
                        (own + text.galley.size().x + gap, own)
                    } else {
                        (own, own + image.width() + gap)
                    };
                    // egui paints an image on its rect rounded to whole device pixels
                    // (`egui::Image::paint_at`): within half a device pixel of its place.
                    // Right to left the text is the atom that shrinks (`button::from_right`),
                    // and egui's atom for it may be wider than its galley, the galley in its
                    // middle: the icon is then pinned from the text side only
                    let near = 0.5 / ppp + 1.0 / 64.0;
                    let icon_off = image.left() - own_icon;
                    assert!(
                        if rtl {
                            icon_off >= -near
                        } else {
                            icon_off.abs() <= near
                        },
                        "{case}: the icon at {}, egui's {own_icon}",
                        image.left()
                    );
                    // egui lays the text on its layout grid (`emath::GUI_ROUNDING`, 1/32)
                    assert!(
                        (text.pos.x - own_pen).abs() <= 1.0 / 32.0 + 1.0 / 64.0,
                        "{case}: the pen at {}, egui's {own_pen}",
                        text.pos.x
                    );
                    let section = text.galley.job.sections.first().ok_or("no section")?;
                    let font = &section.format.font_id;
                    let defs = native_theme_egui::fonts::family_definitions(&ctx, &font.family)
                        .ok_or("no face for the label's family")?;
                    let natural = native_theme_egui::fonts::natural_width(&defs, font, words, ppp)
                        .ok_or(format!("{case}: no natural width"))?
                        as u32;
                    let (icon_x, pen) =
                        native_theme_egui::native_theme::fonts::qt_tool_button_with_icon_x(
                            room.width(),
                            16.0,
                            gap,
                            natural,
                        );
                    let qt = ((room.left() + icon_x) * ppp + 0.5).floor() / ppp;
                    let off = |a: f32, b: f32, by: f32| (a - b).abs() > by;
                    let pen_apart = off(room.left() + pen, own_pen, 1.0 / 32.0 + 1.0 / 64.0);
                    // Qt's places left to right, where a tool button the theme does not fill
                    // would stand at them
                    let ltr_tool = tool && !rtl;
                    apart += usize::from(ltr_tool && (off(qt, own_icon, near) || pen_apart));
                }
            }
        }
    }
    assert!(
        apart > 0,
        "Qt's places and egui's agree everywhere: this proves nothing"
    );
    Ok(())
}

/// K325, K350: under kde-breeze, which states `typography.text_metrics` `QtFontMetrics`, a
/// segment's label and a progress bar's percentage start where KDE's Qt starts the pen of a text
/// it centres across their box (`qt_centred_pen_x` on the text's advance): the segment's rect,
/// and the box at the bar's end the bar records as its `label` part. At scales 1, 1.25 and 1.5;
/// somewhere the pen differs from egui's centring of the text's width.
#[test]
fn a_segments_and_a_progress_bars_text_start_at_qts_pen() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let labels = ["Day", "Week", "Settings"];
    let mut moved = 0;
    for ppp in [1.0, 1.25, 1.5] {
        let control = |ui: &mut egui::Ui| ui.add(SegmentedControl::new(&mut 0, labels));
        let bar = |ui: &mut egui::Ui| {
            ui.add(ProgressBar::new(0.4).desired_width(280.0).show_percentage())
        };
        let mut boxes = Vec::new();
        let (ctx, out, r) = shown(&theme, ppp, control);
        let parts = Parts::of(&r).ok_or("no segment parts")?;
        for (i, words) in labels.iter().enumerate() {
            let rect = parts
                .get(&format!("segment_{i}"))
                .ok_or(format!("no segment_{i}"))?;
            boxes.push((
                format!("segment {words:?}"),
                painted_text(&out, words)?,
                rect,
            ));
        }
        let shapes = (ctx, boxes);
        let (bar_ctx, out, r) = shown(&theme, ppp, bar);
        let parts = Parts::of(&r).ok_or("no bar parts")?;
        let label = parts.get("label").ok_or("no label part")?;
        let drawn = [
            shapes,
            (
                bar_ctx,
                vec![("percentage".to_owned(), painted_text(&out, "40%")?, label)],
            ),
        ];
        for (ctx, boxes) in drawn {
            for (name, text, room) in boxes {
                let case = format!("{name} at {ppp}");
                let qt = qt_pen(&ctx, &text, room).map_err(|e| format!("{case}: {e}"))?;
                assert!(
                    (text.pos.x - qt).abs() <= 1.0 / 64.0,
                    "{case}: at {}, want Qt's {qt} across {room:?}",
                    text.pos.x
                );
                let own = room.center().x - 0.5 * text.galley.size().x;
                moved += usize::from((qt - own).abs() > 1.0 / 64.0);
            }
        }
    }
    assert!(
        moved > 0,
        "Qt's pen and egui's centring agree everywhere: this proves nothing"
    );
    Ok(())
}
