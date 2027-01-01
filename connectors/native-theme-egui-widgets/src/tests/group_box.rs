//! E22: the group box's frame and title (`docs/todo_v0.8.3_correct-values-facts/kde-more.md`
//! K112-K114).

use super::*;

use native_theme_egui::native_theme::Direction;

use crate::group_box::group_box;

/// The top left and the size of the text `words` in a pass.
fn text_box(out: &egui::FullOutput, words: &str) -> Result<egui::Rect, String> {
    flat(&out.shapes)
        .into_iter()
        .find_map(|s| match s {
            egui::Shape::Text(t) if t.galley.text() == words => {
                Some(egui::Rect::from_min_size(t.pos, t.galley.size()))
            }
            _ => None,
        })
        .ok_or(format!("no text {words:?}"))
}

/// A box titled "Network" with one line of content 18 high and 200 wide: the pass, the box and
/// the content's rectangle.
fn network(ctx: &egui::Context) -> (egui::FullOutput, egui::Rect, egui::Rect) {
    let mut content = egui::Rect::NOTHING;
    let (out, shown) = response(ctx, idle(), |ui| {
        group_box(ui, Some("Network"), |ui| {
            let (rect, _) = ui.allocate_exact_size(egui::vec2(200.0, 18.0), egui::Sense::hover());
            content = rect;
        })
        .response
    });
    (out, shown.rect, content)
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.05
}

#[test]
fn the_group_box_frame_and_title_for_three_alignments() -> TestResult {
    for scheme in [egui::Theme::Light, egui::Theme::Dark] {
        for (align, rtl) in [
            ("start", false),
            ("center", false),
            ("end", false),
            ("start", true),
            ("center", true),
            ("end", true),
        ] {
            let theme = patched_theme(
                Preset::KdeBreeze,
                &format!("[widgets.group_box]\ntitle_align = \"{align}\"\n"),
            );
            let direction = if rtl { Direction::Rtl } else { Direction::Ltr };
            let ctx = installed_atlas(&atlas_of(&theme, |c| c.with_direction(direction)));
            ctx.set_theme(scheme);
            let (out, frame, content) = network(&ctx);
            let name = format!("{align} rtl={rtl}");
            assert!(close(frame.height(), 60.0), "{name}: {frame:?}");
            let text = text_box(&out, "Network")?;
            // below the 1 px line and the title's 5
            assert!(close(text.top(), frame.top() + 6.0), "{name}: {text:?}");
            assert!(close(text.height(), 18.0), "{name}: {text:?}");
            assert!(close(content.top(), text.bottom() + 10.0), "{name}");
            assert!(close(content.bottom(), frame.bottom() - 8.0), "{name}");
            assert!(close(content.left(), frame.left() + 8.0), "{name}");
            let leading = match (align, rtl) {
                ("center", _) => {
                    assert!(close(text.center().x, frame.center().x), "{name}: {text:?}");
                    continue;
                }
                (align, rtl) => (align == "start") != rtl,
            };
            if leading {
                assert!(close(text.left(), frame.left() + 2.0), "{name}: {text:?}");
            } else {
                assert!(close(text.right(), frame.right() - 2.0), "{name}: {text:?}");
            }
        }
    }
    Ok(())
}

/// Where the theme states `group_box.title_placement` `above`, the title's line stands on top of
/// the frame, which begins the title padding's bottom under it, over it at a negative one; the
/// title its padding from the frame's side, on the other side from right to left, drawn over the
/// frame, and the contents the container's padding in. Without the code the title is inside.
#[test]
fn a_title_above_stands_on_its_frame() -> TestResult {
    for below in [3.0_f32, -2.0] {
        let patch = format!(
            "[widgets.group_box]\ntitle_align = \"start\"\ntitle_placement = \"above\"\n\
             title_padding = {{ top = 0.0, right = 11.0, bottom = {below:.1}, left = 13.0 }}\n\
             [[widgets.group_box.rules]]\nstates = []\ncontainer.fill = \"#ff0000\"\n"
        );
        let theme = patched_theme(Preset::KdeBreeze, &patch);
        for rtl in [false, true] {
            let direction = if rtl { Direction::Rtl } else { Direction::Ltr };
            let ctx = installed_atlas(&atlas_of(&theme, |c| c.with_direction(direction)));
            let (out, whole, content) = network(&ctx);
            let name = format!("{below} rtl={rtl}");
            let text = text_box(&out, "Network")?;
            let red = |shape: &egui::epaint::RectShape| shape.fill == egui::Color32::RED;
            let frame = (rects(&out).into_iter().find(red)).ok_or("no frame")?.rect;
            assert!(close(text.top(), whole.top()), "{name}: {text:?}");
            assert!(close(text.height(), 18.0), "{name}: {text:?}");
            assert!(close(frame.top(), text.bottom() + below), "{name}");
            assert!(close(frame.bottom(), whole.bottom()), "{name}");
            // the line of 1 and the container's 7, as a box without a title
            assert!(close(content.top(), frame.top() + 8.0), "{name}");
            assert!(close(content.left(), frame.left() + 8.0), "{name}");
            if rtl {
                assert!(close(text.right(), frame.right() - 11.0), "{name}");
            } else {
                assert!(close(text.left(), frame.left() + 13.0), "{name}");
            }
            let shapes = flat(&out.shapes);
            let place = |is: &dyn Fn(&egui::Shape) -> bool| shapes.iter().position(is);
            let ground = place(&|s| matches!(s, egui::Shape::Rect(shape) if red(shape)));
            let title =
                place(&|s| matches!(s, egui::Shape::Text(t) if t.galley.text() == "Network"));
            assert!(ground.is_some() && ground < title, "{name}");
        }
    }
    Ok(())
}

/// KDE's own group box, its title centred, in the stated frame and the title's colour, light and
/// dark.
#[test]
fn the_group_box_is_drawn_in_its_parts() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    for (scheme, context) in [
        (egui::Theme::Light, ThemeContext::light()),
        (egui::Theme::Dark, ThemeContext::dark()),
    ] {
        let r = theme.resolve(&context);
        let ctx = installed(&theme);
        ctx.set_theme(scheme);
        let (out, frame, _) = network(&ctx);
        let part = r
            .group_box
            .container(native_theme_egui::native_theme::WidgetState::NONE);
        let drawn = rects(&out)
            .into_iter()
            .find(|s| s.rect == frame)
            .ok_or("the frame")?;
        let fill = native_theme_egui::fill_of(&part, "group_box.container(NONE).fill")?;
        assert_eq!(Some(drawn.fill), fill);
        assert_eq!(drawn.stroke.width, 1.0);
        assert_eq!(drawn.corner_radius, egui::CornerRadius::same(5));
        assert!(drawn.blur_width == 0.0);
        let title = r
            .group_box
            .title(native_theme_egui::native_theme::WidgetState::NONE);
        let shape = painted_text(&out, "Network")?;
        assert_eq!(
            shape.galley.job.sections.first().map(|s| s.format.color),
            native_theme_egui::text_color_of(&title)
        );
    }
    Ok(())
}

/// Without a title the container's padding holds on all four sides.
#[test]
fn a_group_box_without_a_title_pads_its_content_alike() {
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    let mut content = egui::Rect::NOTHING;
    let (_, shown) = response(&ctx, idle(), |ui| {
        group_box(ui, None, |ui| {
            let (rect, _) = ui.allocate_exact_size(egui::vec2(200.0, 18.0), egui::Sense::hover());
            content = rect;
        })
        .response
    });
    assert_eq!(shown.rect, content.expand(8.0));
}

/// A title wider than the contents widens the box; its sides stay its own padding's.
#[test]
fn a_title_wider_than_its_contents_widens_the_box() -> TestResult {
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    let (out, shown) = response(&ctx, idle(), |ui| {
        group_box(ui, Some("A title wider than what it names"), |ui| {
            ui.allocate_exact_size(egui::vec2(20.0, 18.0), egui::Sense::hover())
        })
        .response
    });
    let text = text_box(&out, "A title wider than what it names")?;
    assert!(close(text.left(), shown.rect.left() + 2.0), "{text:?}");
    assert!(close(text.right(), shown.rect.right() - 2.0), "{text:?}");
    Ok(())
}

/// A container stated without `title_align` and `title_padding`: the title is the first line at
/// the leading side inside the container's padding, the contents egui's item spacing below.
#[test]
fn a_title_without_align_or_padding() -> TestResult {
    let theme = patched_theme(
        Preset::Ios13,
        "[[widgets.group_box.rules]]\nstates = []\n\
         container.padding = { top = 9.0, right = 12.0, bottom = 9.0, left = 12.0 }\n",
    );
    let r = light(&theme);
    assert!(r.group_box.title_align.is_none() && r.group_box.title_padding.is_none());
    let ctx = installed(&theme);
    let (out, frame, content) = network(&ctx);
    let line = egui::Frame::group(&ctx.global_style()).stroke.width;
    let text = text_box(&out, "Network")?;
    assert!(close(text.top(), frame.top() + line + 9.0), "{text:?}");
    assert!(close(text.left(), frame.left() + line + 12.0), "{text:?}");
    let spacing = ctx.global_style().spacing.item_spacing.y;
    assert!(close(content.top(), text.bottom() + spacing), "{content:?}");
    Ok(())
}

/// A title too long for the box is cut with an ellipsis, and its pixels end inside the frame.
#[test]
fn a_cut_title_stays_in_its_box() -> TestResult {
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    let long = "A title wider than the box that it names";
    let (out, shown) = response(&ctx, idle(), |ui| {
        ui.set_max_width(120.0);
        group_box(ui, Some(long), |ui| {
            ui.allocate_exact_size(egui::vec2(20.0, 18.0), egui::Sense::hover())
        })
        .response
    });
    let text = painted_text(&out, long)?;
    assert!(text.galley.elided, "the case");
    let ink = text.galley.mesh_bounds.translate(text.pos.to_vec2());
    let line = shown.rect.shrink(1.0);
    assert!(
        line.contains_rect(ink) && ink.width() > 80.0,
        "{ink:?} in {line:?}"
    );
    assert!(shown.rect.width() <= 120.0, "{:?}", shown.rect);
    Ok(())
}

/// The contents lie as the caller's `Ui` lays out its own, under a title as without one.
#[test]
fn a_titled_box_keeps_the_callers_layout() {
    for title in [None, Some("Network")] {
        let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
        let mut places = Vec::new();
        let _ = response(&ctx, idle(), |ui| {
            places.clear();
            ui.horizontal(|ui| {
                group_box(ui, title, |ui| {
                    for _ in 0..2 {
                        let size = egui::vec2(40.0, 18.0);
                        places.push(ui.allocate_exact_size(size, egui::Sense::hover()).0);
                    }
                })
                .response
            })
            .inner
        });
        let [first, second] = places.as_slice() else {
            panic!("two places, not {places:?}");
        };
        assert_eq!(first.top(), second.top(), "{title:?}");
        assert!(second.left() >= first.right(), "{title:?}: {places:?}");
    }
}

/// A box in a box stands in its contents' room, and each is titled.
#[test]
fn a_box_in_a_box() -> TestResult {
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    let mut inner = egui::Rect::NOTHING;
    let (out, outer) = response(&ctx, idle(), |ui| {
        group_box(ui, Some("Outer"), |ui| {
            inner = group_box(ui, Some("Inner"), |ui| ui.label("Proxy"))
                .response
                .rect;
        })
        .response
    });
    let (first, second) = (text_box(&out, "Outer")?, text_box(&out, "Inner")?);
    assert!(close(inner.top(), first.bottom() + 10.0), "{inner:?}");
    assert!(close(inner.left(), outer.rect.left() + 8.0), "{inner:?}");
    assert!(close(inner.bottom(), outer.rect.bottom() - 8.0));
    assert!(close(second.top(), inner.top() + 6.0), "{second:?}");
    Ok(())
}

/// A disabled box is drawn in the parts' `DISABLED` colours, frame and title, and no other box.
#[test]
fn a_disabled_box_takes_the_disabled_colours() -> TestResult {
    let theme = patched_theme(
        Preset::KdeBreeze,
        "[[widgets.group_box.rules]]\nstates = [\"disabled\"]\ncontainer.fill = \"#ff00ff\"\n\
         container.stroke = { width = 1.0, color = \"#00ff00\" }\n\
         title.color = \"#0000ff\"\n",
    );
    let own = (egui::Color32::from_rgb(255, 0, 255), egui::Color32::GREEN);
    for enabled in [true, false] {
        let ctx = installed(&theme);
        let (out, shown) = response(&ctx, idle(), |ui| {
            ui.add_enabled_ui(enabled, |ui| {
                group_box(ui, Some("Network"), |ui| ui.label("Proxy")).response
            })
            .inner
        });
        let frame = rects(&out)
            .into_iter()
            .find(|s| s.rect == shown.rect)
            .ok_or("the frame")?;
        assert_eq!(
            (frame.fill, frame.stroke.color) == own,
            !enabled,
            "{frame:?}"
        );
        let title = painted_text(&out, "Network")?;
        let color = title.galley.job.sections.first().map(|s| s.format.color);
        assert_eq!(color == Some(egui::Color32::BLUE), !enabled, "{color:?}");
    }
    Ok(())
}

/// Where the theme states nothing of a group box, and with no atlas, it is `Ui::group` with the
/// title as its first label.
#[test]
fn unstated_is_eguis_own_group() {
    for ctx in [bare as fn() -> egui::Context, || {
        installed(&NtTheme::preset(Preset::Ios13))
    }] {
        let (ours, a) = response(&ctx(), at(1.0), |ui| {
            group_box(ui, Some("Network"), |ui| ui.label("Proxy")).response
        });
        let (own, b) = response(&ctx(), at(1.0), |ui| {
            ui.group(|ui| {
                ui.label("Network");
                ui.label("Proxy")
            })
            .response
        });
        assert_eq!(a.rect, b.rect);
        assert_eq!(flat(&ours.shapes), flat(&own.shapes));
    }
}
