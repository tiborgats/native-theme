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
        Preset::Adwaita,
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

/// Where the theme states nothing of a group box, and with no atlas, it is `Ui::group` with the
/// title as its first label.
#[test]
fn unstated_is_eguis_own_group() {
    for ctx in [bare as fn() -> egui::Context, || {
        installed(&NtTheme::preset(Preset::Adwaita))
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
