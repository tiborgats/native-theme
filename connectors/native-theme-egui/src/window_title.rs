//! The place of a window's title along its title bar (`window.title_place`), which egui's
//! `Window` centres between its two buttons (`egui-0.38.1/src/containers/window.rs`, `title_ui`).

use egui::collapsing_header::CollapsingState;
use egui::{Align2, Atom, AtomKind, Atoms, Color32, ContainerAtom, RichText, Vec2};
use native_theme::{Direction, ResolvedTheme, TitleAlign};

/// `title` for `egui::Window::new`, standing along the window's title bar where the theme states
/// it (`window.title_place`): at the leading end of the room between egui's two buttons or at
/// the trailing one, in the theme's reading direction, or as egui itself has it, in the middle;
/// egui's own where the theme states none. A title longer than that room is cut there, an
/// ellipsis at its end, as egui's own, and a collapsed window is as wide as its title and
/// buttons. The window's id and its accessible name stay those of
/// `title`.
///
/// Not for a window made with `Window::auto_sized`, which is as wide as its contents: the title
/// would take all the width there is.
///
/// ```rust,no_run
/// # use native_theme_egui::{egui, native_theme::ResolvedTheme};
/// # fn show(ctx: &egui::Context, theme: &ResolvedTheme) {
/// let title = native_theme_egui::window_title(theme, "Preferences");
/// egui::Window::new(title).show(ctx, |ui| ui.label("…"));
/// # }
/// ```
#[must_use]
pub fn window_title(r: &ResolvedTheme, title: impl Into<RichText>) -> Atoms<'static> {
    let title = title.into();
    let trailing = match r.window.title_place {
        Some(TitleAlign::Start) => false,
        Some(TitleAlign::End) => true,
        _ => return Atoms::new(title),
    };
    let align = if trailing == (r.context.direction == Direction::Rtl) {
        Align2::LEFT_CENTER
    } else {
        Align2::RIGHT_CENTER
    };
    // egui reads the window's id and its accessible name off the title's text atoms
    let named = Atom {
        size: Some(Vec2::ZERO),
        ..Atom::from(title.clone().color(Color32::TRANSPARENT))
    };
    // as wide as the room egui leaves the title, so that nothing is left to its two growing
    // atoms, the title at one end of it
    let placed = AtomKind::closure(move |ui, args| {
        // egui keeps whether the window is collapsed under this id, its area's being its layer's
        // (`Window::show_dyn`); collapsed it is as wide as its title bar's contents
        let collapsing = CollapsingState::load(ui.ctx(), ui.layer_id().id.with("collapsing"));
        let collapsed = collapsing.is_some_and(|state| state.openness(ui.ctx()) <= 0.0);
        let room = if collapsed {
            Vec2::ZERO
        } else {
            Vec2::new(args.available_size.x, 0.0)
        };
        let mut title = ContainerAtom::new(title)
            .wrap_mode(args.wrap_mode)
            .fallback_font(args.fallback_font.clone())
            .align2(align);
        if room.is_finite() {
            title = title.min_size(room);
        }
        AtomKind::Container(Box::new(title)).into_sized(ui, args)
    });
    let placed = Atom {
        shrink: true,
        ..Atom::from(placed)
    };
    // egui keeps its gap after each atom, one without a size too: `named` on the side the title
    // does not stand at
    if align == Align2::LEFT_CENTER {
        Atoms::new((placed, named))
    } else {
        Atoms::new((named, placed))
    }
}
