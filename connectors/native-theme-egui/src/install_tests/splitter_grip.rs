//! The mark in the middle of a panel's separator line ([`splitter_grip`], `splitter.grip`).

use native_theme::{Preset, Theme};

use super::{TestResult, pass, patched, theme_atlas};
use crate::{NativeThemeUiExt as _, PanelSide, Role, RoleVariant, splitter_grip};

/// A grip wider than the line, each state in a colour of its own.
const STATED: &str = "[widgets.splitter]\ndivider_width = 1.0\n\n\
    [[widgets.splitter.rules]]\nstates = []\n\
    grip.fill = \"#00ff00\"\ngrip.min_size = [6.0, 30.0]\ngrip.corners = { radius = 3.0 }\n\n\
    [[widgets.splitter.rules]]\nstates = [\"hover\"]\ngrip.fill = \"#ffff00\"\n\n\
    [[widgets.splitter.rules]]\nstates = [\"pressed\"]\ngrip.fill = \"#ff00ff\"\n";

const WINDOW: egui::Vec2 = egui::vec2(400.0, 300.0);

/// What a pass paints, in order, after the panel's contents: the panel's rectangle with it.
type Painted = (egui::Rect, Vec<egui::epaint::RectShape>);

/// A window of a pane at `side` and a central panel, the grip drawn last, after the events of
/// each of `passes`; `grip` false leaves it out.
fn window(
    theme: &Theme,
    side: PanelSide,
    grip: bool,
    passes: &[Vec<egui::Event>],
) -> Result<Painted, Box<dyn std::error::Error>> {
    let ctx = egui::Context::default();
    theme_atlas(theme)?.install(&ctx);
    ctx.set_theme(egui::Theme::Light);
    let mut panel = egui::Rect::NOTHING;
    let mut shapes = Vec::new();
    for events in passes {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, WINDOW)),
            events: events.clone(),
            focused: true,
            ..Default::default()
        };
        let out = pass(&ctx, input, |ui| {
            ui.native_scope(Role::Splitter, RoleVariant::Normal, |ui| {
                let pane = match side {
                    PanelSide::Left => egui::Panel::left("pane"),
                    PanelSide::Right => egui::Panel::right("pane"),
                    PanelSide::Top => egui::Panel::top("pane"),
                    PanelSide::Bottom => egui::Panel::bottom("pane"),
                };
                let pane = pane.resizable(true).default_size(100.0);
                let pane = pane.show(ui, |ui| ui.take_available_space()).response;
                egui::CentralPanel::default().show(ui, |ui| ui.take_available_space());
                if grip {
                    splitter_grip(ui, (&pane, side), "pane");
                }
                panel = pane.rect;
            });
        });
        shapes = out
            .shapes
            .into_iter()
            .filter_map(|clipped| match clipped.shape {
                egui::Shape::Rect(shape) => Some(shape),
                _ => None,
            })
            .collect();
    }
    Ok((panel, shapes))
}

/// At each side the grip stands in the middle of the line, across it by its first size and along
/// it by its second, with its own corners, over the panel beside, which would hide half of it
/// where it is wider than the line. Nothing would be there without the draw.
#[test]
fn the_grip_stands_in_the_middle_of_the_line_over_both_panels() -> TestResult {
    let theme = patched(Preset::KdeBreeze, STATED)?;
    for side in [
        PanelSide::Left,
        PanelSide::Right,
        PanelSide::Top,
        PanelSide::Bottom,
    ] {
        let (panel, shapes) = window(&theme, side, true, &[vec![], vec![]])?;
        let (centre, size) = match side {
            PanelSide::Left => ((panel.right() - 0.5, panel.center().y), (6.0, 30.0)),
            PanelSide::Right => ((panel.left() + 0.5, panel.center().y), (6.0, 30.0)),
            PanelSide::Top => ((panel.center().x, panel.bottom() - 0.5), (30.0, 6.0)),
            PanelSide::Bottom => ((panel.center().x, panel.top() + 0.5), (30.0, 6.0)),
        };
        let last = shapes.last().ok_or("nothing painted")?;
        let want = egui::Rect::from_center_size(centre.into(), size.into());
        assert_eq!(last.fill, egui::Color32::GREEN, "{side:?}");
        assert!(
            (last.rect.min - want.min).length() < 0.01
                && (last.rect.max - want.max).length() < 0.01,
            "{side:?}: {:?}, want {want:?}",
            last.rect
        );
        assert_eq!(last.corner_radius, egui::CornerRadius::same(3), "{side:?}");
    }
    Ok(())
}

/// Asked once at rest the grip would stay green under the pointer and while it is held.
#[test]
fn the_grip_shows_what_the_pointer_does_to_the_line() -> TestResult {
    let theme = patched(Preset::KdeBreeze, STATED)?;
    let (panel, _) = window(&theme, PanelSide::Left, true, &[vec![], vec![]])?;
    let at = egui::pos2(panel.right() - 0.5, 20.0);
    let over = vec![egui::Event::PointerMoved(at)];
    let press = vec![egui::Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Primary,
        pressed: true,
        modifiers: egui::Modifiers::NONE,
    }];
    let hover = vec![vec![], vec![], over, vec![]];
    let held = [hover.clone(), vec![press, vec![]]].concat();
    for (passes, want) in [
        (hover, egui::Color32::YELLOW),
        (held, egui::Color32::from_rgb(0xff, 0, 0xff)),
    ] {
        let (_, shapes) = window(&theme, PanelSide::Left, true, &passes)?;
        let last = shapes.last().ok_or("nothing painted")?;
        assert_eq!(last.fill, want);
    }
    Ok(())
}

/// A theme that states no grip, or its size alone, paints what it does without the call.
#[test]
fn a_silent_theme_has_no_grip() -> TestResult {
    let size = "[[widgets.splitter.rules]]\nstates = []\ngrip.min_size = [6.0, 30.0]\n";
    for theme in [
        Theme::preset(Preset::KdeBreeze),
        patched(Preset::KdeBreeze, size)?,
    ] {
        let passes = [vec![], vec![]];
        let (_, with) = window(&theme, PanelSide::Left, true, &passes)?;
        let (_, without) = window(&theme, PanelSide::Left, false, &passes)?;
        assert_eq!(with.len(), without.len());
    }
    Ok(())
}
