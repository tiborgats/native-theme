//! The panel a date field's calendar opens in, `calendar.popup`.

use native_theme_egui::egui;
use native_theme_egui::native_theme::{PartStyle, ResolvedTheme, WidgetState};
use native_theme_egui::{Note, padding_of, stroke_width_of};

use crate::{reads, scope};

const FILL_HOME: &str = "calendar.popup.fill";

/// `frame`, a menu's panel under `r`, as `calendar.popup` states it otherwise than
/// `menu.panel`: its fill, its line, where it is one all round, its corners and its padding,
/// each where stated. Its shadow stays the menu's.
pub(super) fn of(mut frame: egui::Frame, r: Option<&ResolvedTheme>) -> egui::Frame {
    let Some(r) = r else {
        return frame;
    };
    let (own, menu) = (&r.calendar.popup, r.menu.panel(WidgetState::NONE));
    let fill = |part: &PartStyle| reads::fill(part, FILL_HOME, &mut Vec::new());
    if let Some(color) = fill(own).filter(|color| fill(&menu) != Some(*color)) {
        frame.fill = color;
    }
    let line = |part: &PartStyle| {
        let width = stroke_width_of(part).and_then(scope::length)?;
        Some(egui::Stroke::new(width, reads::stroke_color_of(part)?))
    };
    if let Some(stroke) = line(own).filter(|stroke| line(&menu) != Some(*stroke)) {
        frame.stroke = stroke;
    }
    let radius = |part: &PartStyle| reads::radius(part, None, None);
    if let Some(radius) = radius(own).filter(|own| radius(&menu) != Some(*own)) {
        frame.corner_radius = egui::CornerRadius::from(radius);
    }
    let margin = &mut frame.inner_margin;
    let sides = [
        &mut margin.top,
        &mut margin.right,
        &mut margin.bottom,
        &mut margin.left,
    ];
    for ((side, own), menu) in sides
        .into_iter()
        .zip(padding_of(own))
        .zip(padding_of(&menu))
    {
        if let Some(room) = own.filter(|_| own != menu).and_then(scope::length) {
            *side = egui::Margin::from(room).left;
        }
    }
    frame
}

/// The fill of the panel egui cannot paint, for `crate::fills_unmapped`.
pub(super) fn noted(r: &ResolvedTheme, unmapped: &mut Vec<Note>) {
    let _ = reads::fill(&r.calendar.popup, FILL_HOME, unmapped);
}
