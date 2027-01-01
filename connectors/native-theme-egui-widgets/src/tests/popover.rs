//! The arrow of a popover (gnome.md E54: 24 wide at the panel, 12 high, its tip on the anchor's
//! edge).

use super::pixels::Picture;
use super::*;

use native_theme_egui::{Note, Surface};

use crate::parts::Parts;
use crate::popover;

/// GNOME's arrow, red, so that it is told from the panel.
const ARROW: &str = "[widgets.popover]\narrow.fill = \"#ff0000\"\narrow.min_size = [24.0, 12.0]\n";

/// What is anchored: far from every edge of the window.
const ANCHOR: egui::Rect =
    egui::Rect::from_min_max(egui::pos2(400.0, 300.0), egui::pos2(460.0, 330.0));

/// A popover of `size` opened at [`ANCHOR`] as `align` lays it: what its third pass drew, the
/// popup's response and its content's rect; by the crate's function, or, not `ours`, by egui's.
fn popped(
    ctx: &egui::Context,
    align: egui::RectAlign,
    size: egui::Vec2,
    ours: bool,
) -> Result<(egui::FullOutput, egui::Response, egui::Rect), String> {
    let mut last = None;
    for step in 1..=3_u8 {
        let mut shown = None;
        let out = pass(ctx, at(f64::from(step)), |ui| {
            let anchor = ui.allocate_rect(ANCHOR, egui::Sense::click());
            let frame = ui.native_frame(Surface::Popover);
            let popup = egui::Popup::from_response(&anchor)
                .align(align)
                .align_alternatives(&[]);
            let content = |ui: &mut egui::Ui| ui.allocate_space(size).1;
            shown = if ours {
                popover::show(popup, frame, content)
            } else {
                popup.frame(frame).show(content)
            };
        });
        last = shown.map(|shown| (out, shown.response, shown.inner));
    }
    last.ok_or_else(|| "the popup is open".into())
}

/// On each side of the anchor the panel stands 12 from it, and the arrow, its sides at 45 degrees,
/// reaches from the panel's edge to the middle of the anchor's; what lies beside the arrow is the
/// popup's, so that nothing under it takes the pointer. Without the code the panel touches the
/// anchor and there is no arrow.
#[test]
fn the_arrow_reaches_from_the_panel_to_the_anchor() -> TestResult {
    use egui::RectAlign as A;
    let size = egui::vec2(120.0, 90.0);
    for (align, down) in [
        (A::BOTTOM, egui::vec2(0.0, 1.0)),
        (A::BOTTOM_START, egui::vec2(0.0, 1.0)),
        (A::TOP, egui::vec2(0.0, -1.0)),
        (A::RIGHT, egui::vec2(1.0, 0.0)),
        (A::LEFT, egui::vec2(-1.0, 0.0)),
    ] {
        let ctx = installed_still(&patched_theme(Preset::Adwaita, ARROW));
        let (out, popup, _) = popped(&ctx, align, size, true)?;
        let parts = Parts::of(&popup).ok_or("no parts")?;
        let panel = parts.get("panel").ok_or("no panel")?;
        let arrow = parts.get("arrow").ok_or("no arrow")?;
        let towards = |rect: egui::Rect, side: f32| {
            let half = 0.5 * side * (rect.width() * down.x.abs() + rect.height() * down.y.abs());
            rect.center() + half * down
        };
        let tip = towards(ANCHOR, 1.0);
        let foot = towards(panel, -1.0);
        let apart = (foot - tip).dot(down);
        assert!((apart - 12.0).abs() <= 0.5, "{align:?}: {apart} apart");
        assert!(popup.rect.contains_rect(arrow), "{align:?}: {arrow:?}");
        assert!(popup.rect.contains_rect(panel), "{align:?}: {panel:?}");
        let picture = Picture::of(&ctx, out.shapes);
        let along = egui::vec2(down.y, down.x);
        let red = |from_tip: f32, aside: f32| {
            let shown = picture.at(egui::Color32::GREEN, tip + from_tip * down + aside * along);
            shown == egui::Color32::RED
        };
        for from_tip in [3.0, 6.0, 9.0, 11.0] {
            for side in [-1.0, 1.0] {
                assert!(red(from_tip, 0.0), "{align:?}: {from_tip} from the tip");
                let inside = side * (from_tip - 1.5);
                assert!(red(from_tip, inside), "{align:?}: {from_tip}, {inside}");
                let outside = side * (from_tip + 1.5);
                assert!(!red(from_tip, outside), "{align:?}: {from_tip}, {outside}");
            }
        }
    }
    Ok(())
}

/// A popover of a theme that states the size it grows from is drawn, its panel, its arrow and its
/// content, so large about the arrow's tip on its way in, and laid where it is at rest. Without the
/// code it stands at its size and only fades.
#[test]
fn the_popover_grows_about_its_arrows_tip() -> TestResult {
    use native_theme_egui::native_theme::{Timing, Transition};
    use native_theme_egui::{Role, RoleVariant};
    let theme = patched_theme(Preset::Adwaita, ARROW).with_transform(|r| {
        r.popover.entrance_scale = Some(0.5);
        r.popover.panel.transition = Some(Transition {
            duration_ms: 1000,
            delay_ms: 0,
            timing: Timing::Linear,
        });
    });
    let ctx = installed_atlas(&atlas_of(&theme, |ctx| ctx));
    let mut last = None;
    let content = egui::Color32::from_rgb(0, 255, 0);
    // the pass egui measures it in, one half-way, and one at rest
    for time in [1.0, 1.495, 5.0] {
        let input = egui::RawInput {
            predicted_dt: 0.01,
            ..at(time)
        };
        let mut shown = None;
        let out = pass(&ctx, input, |ui| {
            let anchor = ui.allocate_rect(ANCHOR, egui::Sense::click());
            let frame = ui.native_frame(Surface::Popover);
            let popup = egui::Popup::from_response(&anchor)
                .align(egui::RectAlign::BOTTOM)
                .align_alternatives(&[]);
            shown = popover::show(popup, frame, |ui| {
                ui.native_set_style(Role::Popover, RoleVariant::Normal);
                let (_, rect) = ui.allocate_space(egui::vec2(120.0, 90.0));
                ui.painter().rect_filled(rect, 0.0, content);
                rect
            });
        });
        if time < 1.1 {
            continue;
        }
        let shown = shown.ok_or("the popup is open")?;
        let arrow = Parts::of(&shown.response).and_then(|parts| parts.get("arrow"));
        let tip = arrow.ok_or("no arrow")?.center_top();
        let moved = out.shapes.iter().find_map(|clipped| {
            let is_content = |shape| matches!(shape, egui::Shape::Rect(r) if r.rect == shown.inner);
            let mut shapes = flat_shape(clipped.shape.clone()).into_iter();
            shapes
                .any(is_content)
                .then_some(clipped.transform_after_tessellation)
        });
        let of_arrow = out.shapes.iter().find_map(|clipped| {
            let mut shapes = flat_shape(clipped.shape.clone()).into_iter();
            shapes
                .any(|shape| match shape {
                    egui::Shape::Path(path) => {
                        path.points.iter().any(|at| (*at - tip).length() < 0.01)
                    }
                    _ => false,
                })
                .then_some(clipped.transform_after_tessellation)
        });
        let want = if time < 2.0 { 0.75 } else { 1.0 };
        for moved in [moved.ok_or("no content")?, of_arrow.ok_or("no arrow")?] {
            assert!((moved.scaling - want).abs() < 1e-3, "{time}: {moved:?}");
            let off = (moved * tip - tip).length();
            assert!(off < 0.01, "{time}: the tip {off} off");
        }
        if let Some(before) = last {
            assert_eq!(before, shown.inner, "laid where it is at rest");
        }
        last = Some(shown.inner);
    }
    Ok(())
}

/// A panel narrower than the anchor, laid at its start, has the arrow as near to the anchor's
/// middle as its round corner leaves room. Without the limit the arrow would stand past the
/// panel's end.
#[test]
fn the_arrow_stays_between_the_panels_corners() -> TestResult {
    let ctx = installed_still(&patched_theme(Preset::Adwaita, ARROW));
    let size = egui::vec2(20.0, 20.0);
    let mut wide = None;
    for step in 1..=3_u8 {
        let _ = pass(&ctx, at(f64::from(step)), |ui| {
            let long = egui::Rect::from_min_size(ANCHOR.min, egui::vec2(600.0, 30.0));
            let anchor = ui.allocate_rect(long, egui::Sense::click());
            let frame = ui.native_frame(Surface::Popover);
            let popup = egui::Popup::from_response(&anchor).align_alternatives(&[]);
            wide = popover::show(popup, frame, |ui| ui.allocate_space(size).1)
                .map(|shown| (shown.response, frame));
        });
    }
    let (popup, frame) = wide.ok_or("the popup is open")?;
    let parts = Parts::of(&popup).ok_or("no parts")?;
    let panel = parts.get("panel").ok_or("no panel")?;
    let arrow = parts.get("arrow").ok_or("no arrow")?;
    let corner = f32::from(frame.corner_radius.ne);
    let room = panel.width() - corner - corner;
    let end = if room >= 24.0 {
        panel.right() - corner
    } else {
        panel.center().x + 12.0
    };
    assert!((arrow.right() - end).abs() < 0.01, "{arrow:?} in {panel:?}");
    Ok(())
}

/// Over every preset, none of which states an arrow yet, and where the popup lies over its anchor
/// under a theme that states one, the popup is egui's own to the shape.
#[test]
fn without_an_arrow_the_popup_is_eguis() -> TestResult {
    let size = egui::vec2(120.0, 90.0);
    let over = egui::RectAlign::from_align2(egui::Align2::CENTER_CENTER);
    let mut cases: Vec<_> = Preset::ALL
        .iter()
        .map(|&preset| (NtTheme::preset(preset), egui::RectAlign::BOTTOM_START))
        .filter(|(theme, _)| light(theme).popover.arrow.min_size == [None, None])
        .collect();
    assert!(!cases.is_empty());
    cases.push((patched_theme(Preset::Adwaita, ARROW), over));
    for (theme, align) in cases {
        let drawn = |ours| -> Result<_, String> {
            let ctx = installed_still(&theme);
            let (out, popup, content) = popped(&ctx, align, size, ours)?;
            Ok((flat(&out.shapes), popup.rect, content))
        };
        assert_eq!(drawn(true)?, drawn(false)?);
    }
    Ok(())
}

/// Near the window's lower edge the popup stands above its anchor, the arrow at its foot; where it
/// may stand below alone, egui moves it up over the anchor, and it has no arrow. Without the
/// second rule the arrow would point up into the popup's own anchor from a panel that lies on it.
#[test]
fn at_the_windows_edge_the_popup_turns_or_has_no_arrow() -> TestResult {
    let ctx = installed_still(&patched_theme(Preset::Adwaita, ARROW));
    for turns in [true, false] {
        let mut last = None;
        for step in 1..=4_u8 {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(800.0, 360.0),
                )),
                ..at(f64::from(step) + if turns { 0.0 } else { 10.0 })
            };
            let _ = pass(&ctx, input, |ui| {
                let anchor = ui.allocate_rect(ANCHOR, egui::Sense::click());
                let frame = ui.native_frame(Surface::Popover);
                let mut popup = egui::Popup::from_response(&anchor)
                    .id(egui::Id::unique(("edge", turns)))
                    .align(egui::RectAlign::BOTTOM);
                if !turns {
                    popup = popup.align_alternatives(&[]);
                }
                let size = egui::vec2(120.0, 90.0);
                last = popover::show(popup, frame, |ui| ui.allocate_space(size).1);
            });
        }
        let popup = last.ok_or("the popup is open")?.response;
        let parts = Parts::of(&popup).ok_or("no parts")?;
        let panel = parts.get("panel").ok_or("no panel")?;
        let arrow = parts.get("arrow");
        if turns {
            let arrow = arrow.ok_or("no arrow")?;
            assert!(panel.bottom() < ANCHOR.top(), "{panel:?}");
            assert!((arrow.bottom() - ANCHOR.top()).abs() <= 1.0, "{arrow:?}");
        } else {
            assert!(panel.intersects(ANCHOR), "{panel:?}");
            assert_eq!(arrow, None);
        }
    }
    Ok(())
}

/// A panel that fits below its anchor only without the arrow, and not above it, stands at the
/// anchor's right in every pass, as far off as the popup's own gap and the arrow are. Without the
/// rule it would stand below it in every second pass: beside the anchor its size has no arrow's
/// room in its height, and egui would find it to fit there.
#[test]
fn the_side_does_not_hang_on_the_last_passes() -> TestResult {
    let ctx = installed_still(&patched_theme(Preset::Adwaita, ARROW));
    let anchored = egui::Rect::from_min_max(egui::pos2(100.0, 150.0), egui::pos2(160.0, 180.0));
    for gap in [0.0, 4.0] {
        for step in 1..=8_u8 {
            let mut shown = None;
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(800.0, 360.0),
                )),
                ..at(f64::from(step) + 10.0 * f64::from(gap))
            };
            let _ = pass(&ctx, input, |ui| {
                let anchor = ui.allocate_rect(anchored, egui::Sense::click());
                let frame = ui.native_frame(Surface::Popover);
                let popup = egui::Popup::from_response(&anchor)
                    .id(egui::Id::unique(("sides", gap as u8)))
                    .align(egui::RectAlign::BOTTOM)
                    .gap(gap);
                let size = egui::vec2(120.0, 170.0 - gap - frame.total_margin().sum().y);
                shown = popover::show(popup, frame, |ui| ui.allocate_space(size).1);
            });
            // egui measures it in the first
            if step == 1 {
                continue;
            }
            let popup = shown.ok_or("the popup is open")?.response;
            let parts = Parts::of(&popup).ok_or("no parts")?;
            let panel = parts.get("panel").ok_or("no panel")?;
            assert!((panel.height() - 170.0 + gap).abs() <= 1.0, "{panel:?}");
            let apart = panel.left() - anchored.right();
            assert!((apart - 12.0 - gap).abs() <= 0.5, "{step}: {panel:?}");
            assert!(parts.get("arrow").is_some(), "{step}: no arrow");
        }
    }
    Ok(())
}

/// An arrow with a line of its own has it along its two free sides, inside them, and none at the
/// panel; one whose fill is unstated (material-3's) has the panel's. Without the code neither is
/// drawn.
#[test]
fn the_arrows_own_line_and_the_panels_fill() -> TestResult {
    let patch = "[widgets.popover]\npanel.fill = \"#0000ff\"\narrow.min_size = [24.0, 12.0]\n\
        arrow.stroke = { width = 2.0, color = \"#ff0000\" }\n";
    let ctx = installed_still(&patched_theme(Preset::Material3, patch));
    let size = egui::vec2(120.0, 90.0);
    let (out, _, _) = popped(&ctx, egui::RectAlign::BOTTOM, size, true)?;
    let picture = Picture::of(&ctx, out.shapes);
    let tip = ANCHOR.center_bottom();
    let shown =
        |aside: f32, down: f32| picture.at(egui::Color32::GREEN, tip + egui::vec2(aside, down));
    // 8 below the tip the side is 8 aside, its line from there 2.8 inwards
    for side in [-1.0, 1.0] {
        assert_eq!(shown(side * 6.6, 8.0), egui::Color32::RED);
    }
    assert_eq!(shown(0.0, 8.0), egui::Color32::BLUE);
    assert_eq!(shown(0.0, 12.0), egui::Color32::BLUE, "no line at the foot");
    Ok(())
}

/// A translucent panel with no line is no darker at the arrow's foot than beside it, and the
/// arrow as dark as the panel. Without the rule the arrow lies over the panel's first pixel, which
/// is drawn twice there.
#[test]
fn a_translucent_arrow_does_not_lie_over_its_panel() -> TestResult {
    let patch = "[widgets.popover]\narrow.fill = \"#0000ff80\"\narrow.min_size = [24.0, 12.0]\n";
    let ctx = installed_still(&patched_theme(Preset::Adwaita, patch));
    let mut last = None;
    for step in 1..=3_u8 {
        let mut shown = None;
        let out = pass(&ctx, at(f64::from(step)), |ui| {
            let anchor = ui.allocate_rect(ANCHOR, egui::Sense::click());
            let frame = ui
                .native_frame(Surface::Popover)
                .fill(egui::Color32::from_rgba_unmultiplied(0, 0, 255, 128))
                .stroke(egui::Stroke::NONE)
                .shadow(egui::Shadow::NONE);
            let popup = egui::Popup::from_response(&anchor).align(egui::RectAlign::BOTTOM);
            let size = egui::vec2(120.0, 90.0);
            shown = popover::show(popup, frame, |ui| ui.allocate_space(size).1);
        });
        last = shown.map(|shown| (out, shown.response));
    }
    let (out, popup) = last.ok_or("the popup is open")?;
    let panel = Parts::of(&popup).and_then(|parts| parts.get("panel"));
    let panel = panel.ok_or("no panel")?;
    let picture = Picture::of(&ctx, out.shapes);
    let shown = |aside: f32, down: f32| {
        let at = panel.center_top() + egui::vec2(aside, down);
        picture.at(egui::Color32::GREEN, at)
    };
    let own = shown(0.0, 20.0);
    assert_ne!(own, egui::Color32::GREEN);
    assert_eq!(shown(0.0, 0.5), shown(30.0, 0.5), "its first pixel");
    for down in [0.5, 1.5, -3.5] {
        let mut channels = shown(0.0, down).to_array().into_iter().zip(own.to_array());
        assert!(channels.all(|(a, b)| a.abs_diff(b) <= 1), "{down}");
    }
    Ok(())
}

/// An arrow with no fill of its own goes on in its panel's linear gradient: above a panel whose
/// gradient runs down it has its first colour, and above one whose gradient runs to the right the
/// colour over its place; a gradient of its own runs over the arrow's box. In one colour it had the
/// one halfway along.
#[test]
fn an_arrow_has_the_gradients_colour_at_its_place() -> TestResult {
    use native_theme_egui::native_theme::{Color, GradientStop, Paint, PaintLayer, PartStated};
    for (own, angle_deg) in [(false, 180.0_f32), (false, 90.0), (true, 180.0)] {
        let case = format!("its own {own}, {angle_deg} degrees");
        let stops = [
            (0.0, Color::rgb(1.0, 0.0, 0.0)),
            (1.0, Color::rgb(0.0, 0.0, 1.0)),
        ]
        .map(|(offset, color)| GradientStop { offset, color });
        let gradient = Paint::layers(vec![PaintLayer::LinearGradient {
            angle_deg,
            stops: std::sync::Arc::from(stops),
            blend: Default::default(),
        }]);
        let theme = patched_theme(Preset::Adwaita, ARROW).with_transform(move |r| {
            let (panel, arrow) = (&mut r.popover.panel, &mut r.popover.arrow);
            let part = if own {
                arrow
            } else {
                arrow.stated = arrow.stated.difference(PartStated::FILL);
                panel
            };
            part.fill = gradient.clone();
            part.stated = part.stated.union(PartStated::FILL);
        });
        let ctx = installed_still(&theme);
        let size = egui::vec2(120.0, 90.0);
        let (out, popup, _) = popped(&ctx, egui::RectAlign::BOTTOM_START, size, true)?;
        let parts = Parts::of(&popup).ok_or("no parts")?;
        let panel = parts.get("panel").ok_or("no panel")?;
        let arrow = parts.get("arrow").ok_or("no arrow")?;
        let over = if own { arrow } else { panel };
        let picture = Picture::of(&ctx, out.shapes);
        for (down, aside) in [(4.5, 0.0), (10.5, -6.0), (10.5, 0.0), (10.5, 6.0)] {
            let at = egui::pos2(arrow.center().x + aside + 0.5, arrow.top() + down);
            let along = if angle_deg == 90.0 {
                (at.x - over.left()) / over.width()
            } else {
                (at.y - over.top()) / over.height()
            };
            let t = along.clamp(0.0, 1.0);
            let level = |share: f32| (255.0 * share).round() as u8;
            let want = egui::Color32::from_rgb(level(1.0 - t), 0, level(t));
            let shown = picture.at(egui::Color32::GREEN, at);
            let apart = super::pixels::apart(shown, want);
            assert!(apart <= 3, "{case}, {at:?}: {shown:?}, want {want:?}");
        }
    }
    Ok(())
}

/// A fill of radial gradients alone, which has no one colour for egui to paint (a linear one has,
/// halfway along it), is noted at its home. Without the code nothing says why there is no arrow.
#[test]
fn an_arrow_of_gradients_alone_is_noted() {
    use native_theme_egui::native_theme::{Color, GradientStop, Paint, PaintLayer};
    let stops = [(0.0, Color::BLACK), (1.0, Color::TRANSPARENT)]
        .map(|(offset, color)| GradientStop { offset, color });
    let gradient = Paint::layers(vec![PaintLayer::RadialGradient {
        center: [0.5, 0.5],
        radius: 0.5,
        stops: std::sync::Arc::from(stops),
        blend: Default::default(),
    }]);
    let theme = patched_theme(Preset::Adwaita, ARROW)
        .with_transform(move |r| r.popover.arrow.fill = gradient.clone());
    let home = Note::unmapped("popover.arrow.fill");
    assert!(crate::fills_unmapped(&light(&theme)).contains(&home));
    let stated = patched_theme(Preset::Adwaita, ARROW);
    assert!(!crate::fills_unmapped(&light(&stated)).contains(&home));
}
