//! A group box: a frame round related controls, with a title inside it (the 0.8.3 spec, E22).

use native_theme_egui::convert::to_margin;
use native_theme_egui::egui;
use native_theme_egui::native_theme::{
    Direction, PartStated, ResolvedTheme, TextStated, TitleAlign, WidgetState,
};
use native_theme_egui::{
    NativeThemeUiExt as _, Note, Surface, ThemeAtlas, padding_of, stroke_color_over,
};

use crate::{reads, scope, text};

/// A box of related controls: the frame [`Surface::GroupBox`], `title` where one is given, and
/// the contents `add`.
///
/// **Tier C.** egui's `Ui::group` is the frame alone. The title is drawn in `group_box.title`,
/// its line box `group_box.title_padding`'s top below the line's inner edge; across,
/// `group_box.title_align` stands it at the leading side, its padding from the line's inner edge,
/// at the trailing side, or centred between the two, from right to left
/// (`ThemeContext::direction`) mirrored. The contents start the title padding's bottom below it,
/// in place of the container's top padding, which a box without a title keeps. A title too long
/// for its room is cut with an ellipsis. In a disabled `Ui` the frame's colours and the title are
/// the theme's `DISABLED` ones. The contents are laid out as the `Ui` lays out its own, with a
/// title and without.
///
/// A container stated without `title_align` has its title at the leading side; one stated
/// without `title_padding` has it as the first line inside the container's padding, the contents
/// after it at egui's own item spacing. Where the theme states nothing of a group box, or no
/// atlas is installed, it is `Ui::group` with the title as a label of its own.
///
/// ```rust,no_run
/// use native_theme_egui_widgets::connector::egui;
/// use native_theme_egui_widgets::group_box::group_box;
///
/// fn network(ui: &mut egui::Ui, proxy: &mut bool) {
///     group_box(ui, Some("Network"), |ui| ui.checkbox(proxy, "Use a proxy"));
/// }
/// ```
pub fn group_box<R>(
    ui: &mut egui::Ui,
    title: Option<&str>,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> egui::InnerResponse<R> {
    let atlas = ThemeAtlas::from_ctx(ui.ctx());
    let themed = atlas
        .as_ref()
        .and_then(|a| Some((a, a.resolved(ui.ctx()).filter(|r| stated(r))?)));
    let Some((atlas, r)) = themed else {
        return ui.group(|ui| {
            if let Some(title) = title {
                ui.label(title);
            }
            add(ui)
        });
    };
    let mut frame = ui.native_frame(Surface::GroupBox);
    if !ui.is_enabled() {
        disabled(&mut frame, r, &mut Vec::new());
    }
    let Some(title) = title else {
        return frame.show(ui, add);
    };
    titled(ui, (atlas, r), frame, title, add)
}

/// Whether the theme `r` states anything of a group box.
fn stated(r: &ResolvedTheme) -> bool {
    let g = &r.group_box;
    g.container(WidgetState::NONE).stated != PartStated::default()
        || g.title(WidgetState::NONE).stated != TextStated::default()
        || g.title_align.is_some()
        || g.title_padding.is_some()
}

/// `frame` in the colours of `group_box.container(DISABLED)`, its line as thick as at rest.
fn disabled(frame: &mut egui::Frame, r: &ResolvedTheme, unmapped: &mut Vec<Note>) {
    let part = r.group_box.container(WidgetState::DISABLED);
    if let Some(fill) = reads::fill(&part, "group_box.container(DISABLED).fill", unmapped) {
        frame.fill = fill;
    }
    if let Some(color) = reads::stroke_color_of(&part).filter(|_| frame.stroke.width > 0.0) {
        frame.stroke.color = stroke_color_over(&part, color, Some(frame.fill));
    }
}

/// Where a title stands along its box's top edge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Side {
    Start,
    Center,
    End,
}

impl Side {
    /// `group_box.title_align`: the leading side where the theme states none, and where it states
    /// one this version does not know, a [`Note::Unmapped`] then.
    fn of(r: &ResolvedTheme, unmapped: &mut Vec<Note>) -> Self {
        match r.group_box.title_align {
            None | Some(TitleAlign::Start) => Self::Start,
            Some(TitleAlign::Center) => Self::Center,
            Some(TitleAlign::End) => Self::End,
            Some(_) => {
                unmapped.push(Note::unmapped("group_box.title_align"));
                Self::Start
            }
        }
    }
}

/// [`group_box`] with a title under the theme `r` of `atlas`, in `frame`.
fn titled<R>(
    ui: &mut egui::Ui,
    (atlas, r): (&ThemeAtlas, &ResolvedTheme),
    mut frame: egui::Frame,
    title: &str,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> egui::InnerResponse<R> {
    let state = if ui.is_enabled() {
        WidgetState::NONE
    } else {
        WidgetState::DISABLED
    };
    let margin = frame.inner_margin;
    let side = |v: i8| f32::from(v);
    // the room from the line's inner edge to the contents, which holds a sided line beside the
    // container's padding (`SurfaceSource::lines`)
    let [top, ..] = padding_of(&r.group_box.container(WidgetState::NONE));
    let own = egui::Frame::group(ui.style()).inner_margin;
    let padded = to_margin(own, [top, None, None, None]).top;
    let beside = (side(margin.top) - side(padded)).max(0.0);
    let lengths = r.group_box.title_padding.and_then(|p| {
        Some(egui::epaint::MarginF32 {
            left: scope::length(p.left)?,
            right: scope::length(p.right)?,
            top: scope::length(p.top)?,
            bottom: scope::length(p.bottom)?,
        })
    });
    let room = lengths.unwrap_or(egui::epaint::MarginF32 {
        left: side(margin.left),
        right: side(margin.right),
        top: side(padded),
        bottom: ui.spacing().item_spacing.y,
    });
    let (left, right) = (side(margin.left), side(margin.right));
    frame.inner_margin.top = 0;
    let style = r.group_box.title(state);
    let layout = *ui.layout();
    let shown = frame.show(ui, |ui| {
        ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
            let widest = ui.available_width() + left + right - room.left - room.right;
            let words = text::rich(ui, atlas, &style, title);
            let galley = text::line(ui, words, widest.max(0.0));
            let size = galley.size();
            let between = ui.spacing().item_spacing.y;
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.add_space(beside + room.top);
            let width = size.x + room.left + room.right - left - right;
            let (rect, response) =
                ui.allocate_exact_size(egui::vec2(width.max(0.0), size.y), egui::Sense::hover());
            response.widget_info(|| {
                egui::WidgetInfo::labeled(egui::Role::Label, ui.is_enabled(), title)
            });
            // the title is placed once the box's width is known
            let slot = ui.painter().add(egui::Shape::Noop);
            ui.add_space(room.bottom);
            ui.spacing_mut().item_spacing.y = between;
            let inner = ui.with_layout(layout, add).inner;
            let top = text::centred(ui.ctx(), &galley, rect.center().y, Some(&style));
            let placed = (slot, galley, top, ui.painter().clone());
            (inner, placed, ui.visuals().text_color())
        })
        .inner
    });
    let (inner, (slot, galley, y, painter), fallback) = shown.inner;
    let line = frame.stroke.width + frame.outer_margin.leftf();
    let inside = shown.response.rect.x_range().shrink(line);
    let (from, to) = (inside.min + room.left, inside.max - room.right);
    let rtl = r.context.direction == Direction::Rtl;
    let x = match (Side::of(r, &mut Vec::new()), rtl) {
        (Side::Start, false) | (Side::End, true) => from,
        (Side::End, false) | (Side::Start, true) => to - galley.size().x,
        (Side::Center, _) => 0.5 * (from + to - galley.size().x),
    };
    painter.set(
        slot,
        egui::epaint::TextShape::new(egui::pos2(x, y), galley, fallback),
    );
    egui::InnerResponse::new(inner, shown.response)
}

/// What the group box of the theme `r` states that this version does not draw: a `title_align` it
/// does not know, a disabled box's fill of gradients alone.
pub(crate) fn noted(r: &ResolvedTheme, unmapped: &mut Vec<Note>) {
    let _ = Side::of(r, unmapped);
    let container = r.group_box.container(WidgetState::DISABLED);
    let _ = reads::fill(&container, "group_box.container(DISABLED).fill", unmapped);
}
