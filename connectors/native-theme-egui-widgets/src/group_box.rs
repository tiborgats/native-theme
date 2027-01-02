//! A group box: a frame round related controls, with a title inside it (the 0.8.3 spec, E22).

use std::sync::Arc;

use native_theme_egui::convert::to_margin;
use native_theme_egui::egui;
use native_theme_egui::native_theme::fonts::{
    MnemonicControlKind, MnemonicEffect, MnemonicLineHost,
};
use native_theme_egui::native_theme::{
    Direction, PartStated, ResolvedTheme, TextStated, TextStyle, TitleAlign, TitlePlacement,
    WidgetState,
};
use native_theme_egui::{
    NativeThemeUiExt as _, Note, Surface, ThemeAtlas, padding_of, stroke_color_over,
};

use crate::menu::mnemonic::{self, Keep, Marked};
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
/// for its room is cut with an ellipsis. Where the theme states `group_box.title_placement`
/// `Above`, the title's line stands on top of the frame instead, which begins the title padding's
/// bottom under it, the title its left or right from the frame's side, and the contents keep the
/// container's top padding. In a disabled `Ui` the frame's colours and the title are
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
    laid(ui, title.map(Title::Plain), add)
}

/// [`group_box`] with a `title` written with Qt's mnemonics, as [`crate::menu::Item::mnemonic`]
/// reads it: `&x` marks x, `&&` is a literal `&` (`native_theme::fonts::qt_mnemonic`, K599 to
/// K602), shown with its marks stripped. Where the theme states a mode
/// (`typography.mnemonic_underline`, kde-breeze), the marked character is underlined while the
/// mode shows the line (K627; Qt's band where the theme states `typography.mnemonic_line`
/// `qt_band`, K667 to K669, K1029); and Alt with its letter, while every menu is closed, gives the
/// focus to the first widget of the contents that takes one, in the order they are laid, and
/// changes nothing else (K619), on the box's turn where other controls, titles of the window's bar
/// or shortcuts handed in (`menu::alt_shortcuts`) share the letter too (K650), by core's
/// `fonts::mnemonic_in_window`. A widget that takes no focus and one that is not visible are
/// passed over; a disabled one in front is not: nothing gets the focus then, nor in a box where no
/// widget takes one, and the key is used up (K657). A box in a disabled `Ui` takes no letter and
/// leaves every tie (K623). Where the theme states no mode, the marks are stripped alone, no line
/// and no key. A group box that can be checked is not built.
///
/// ```rust,no_run
/// use native_theme_egui_widgets::connector::egui;
/// use native_theme_egui_widgets::group_box::group_box_mnemonic;
///
/// fn network(ui: &mut egui::Ui, proxy: &mut bool) {
///     group_box_mnemonic(ui, "&Network", |ui| ui.checkbox(proxy, "Use a proxy"));
/// }
/// ```
pub fn group_box_mnemonic<R>(
    ui: &mut egui::Ui,
    title: &str,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> egui::InnerResponse<R> {
    let id = ui
        .next_auto_id()
        .with("native_theme_egui_widgets::group_box");
    // Alt and its letter of this pass, before the contents are laid, so that the one it goes to
    // gains the focus as it is laid: the first as the pass before laid them, which the key reaches
    if mnemonic::control_key(ui, id) == Some(MnemonicEffect::FocusFirstChild)
        && let Some(first) = ui.data(|d| d.get_temp::<Option<egui::Id>>(id)).flatten()
    {
        ui.memory_mut(|m| m.request_focus(first));
    }
    let offered = (Marked::new(title).mark(), ui.is_enabled());
    // before the contents, as Qt makes the box before its children (K621: a tie's turns)
    mnemonic::offer(ui, id, offered, MnemonicControlKind::GroupBox);
    let layer = ui.layer_id();
    let before = ui
        .ctx()
        .viewport(|v| v.this_pass.widgets.get_layer(layer).count());
    let shown = laid(ui, Some(Title::Marked(title)), add);
    let first = first_child(ui.ctx(), layer, before);
    ui.data_mut(|d| d.insert_temp(id, first));
    shown
}

/// The widget Alt and a group box's letter gives the focus (K657), of those laid in `layer` in
/// this pass after its first `before`: the first that is visible and takes the focus, where it is
/// enabled.
fn first_child(ctx: &egui::Context, layer: egui::LayerId, before: usize) -> Option<egui::Id> {
    ctx.viewport(|v| {
        let mut contents = v.this_pass.widgets.get_layer(layer).skip(before);
        let first = contents.find(|w| w.visible && w.sense.is_focusable())?;
        first.enabled.then_some(first.id)
    })
}

/// A group box's title as the application gives it.
#[derive(Clone, Copy, Debug)]
enum Title<'a> {
    /// Shown as it is ([`group_box`]).
    Plain(&'a str),
    /// Written with Qt's `&` marks ([`group_box_mnemonic`]).
    Marked(&'a str),
}

/// A group box titled `title`, round the contents `add`.
fn laid<R>(
    ui: &mut egui::Ui,
    title: Option<Title<'_>>,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> egui::InnerResponse<R> {
    let atlas = ThemeAtlas::from_ctx(ui.ctx());
    let resolved = atlas
        .as_ref()
        .and_then(|a| Some((a, a.resolved(ui.ctx())?)));
    let Some((atlas, r)) = resolved.filter(|(_, r)| stated(r)) else {
        return ui.group(|ui| {
            match title {
                Some(Title::Plain(title)) => {
                    ui.label(title);
                }
                Some(Title::Marked(title)) => {
                    marked_label(ui, resolved.map(|(_, r)| r), &Marked::new(title));
                }
                None => {}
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

/// The title `marked` as a label of egui's own in a box the theme states nothing of: its marks
/// stripped, and its line painted while the theme `r`'s mode shows it, where it is one line.
fn marked_label(ui: &mut egui::Ui, r: Option<&ResolvedTheme>, marked: &Marked) {
    let font = egui::FontSelection::Default;
    let line = r.filter(|r| mnemonic::line_shown(ui, r)).and_then(|r| {
        let keep = match r.context.direction {
            Direction::Rtl => Keep::Right,
            _ => Keep::Left,
        };
        let galley = marked.galley(ui, r, font.clone(), true, keep);
        (galley.size().x <= ui.available_width()).then_some((r, galley))
    });
    let Some((r, galley)) = line else {
        let words = marked.stripped(ui, font);
        ui.label(words);
        return;
    };
    let first = text::next_shape(ui);
    ui.label(galley.clone());
    marked.underline(ui, r, first, &galley, MnemonicLineHost::Control);
}

/// Whether the theme `r` states anything of a group box.
fn stated(r: &ResolvedTheme) -> bool {
    let g = &r.group_box;
    g.container(WidgetState::NONE).stated != PartStated::default()
        || g.title(WidgetState::NONE).stated != TextStated::default()
        || g.title_align.is_some()
        || g.title_padding.is_some()
        || g.title_placement.is_some()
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
    title: Title<'_>,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> egui::InnerResponse<R> {
    if r.group_box.title_placement == Some(TitlePlacement::Above) {
        return above(ui, (atlas, r), frame, title, add);
    }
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
    let style = r.group_box.title(state_of(ui));
    let layout = *ui.layout();
    let keep = kept(r);
    let shown = frame.show(ui, |ui| {
        ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
            let widest = ui.available_width() + left + right - room.left - room.right;
            let widest = widest.max(0.0);
            let (galley, underlined) = lettered(ui, (atlas, r), &style, title, (widest, keep));
            let size = galley.size();
            let between = ui.spacing().item_spacing.y;
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.add_space(beside + room.top);
            let width = size.x + room.left + room.right - left - right;
            let (rect, response) =
                ui.allocate_exact_size(egui::vec2(width.max(0.0), size.y), egui::Sense::hover());
            response.widget_info(|| {
                egui::WidgetInfo::labeled(egui::Role::Label, ui.is_enabled(), galley.text())
            });
            // the title is placed once the box's width is known
            let slot = ui.painter().add(egui::Shape::Noop);
            ui.add_space(room.bottom);
            ui.spacing_mut().item_spacing.y = between;
            let inner = ui.with_layout(layout, add).inner;
            let top = text::centred(ui.ctx(), &galley, rect.center().y, Some(&style));
            let placed = (slot, galley, top, ui.painter().clone());
            (inner, placed, underlined, ui.visuals().text_color())
        })
        .inner
    });
    let (inner, (slot, galley, y, painter), underlined, fallback) = shown.inner;
    let line = frame.stroke.width + frame.outer_margin.leftf();
    let inside = shown.response.rect.x_range().shrink(line);
    let (from, to) = (inside.min + room.left, inside.max - room.right);
    let x = match keep {
        Keep::Left => from,
        Keep::Right => to - galley.size().x,
        Keep::Centre => 0.5 * (from + to - galley.size().x),
    };
    painter.set(
        slot,
        egui::epaint::TextShape::new(egui::pos2(x, y), galley.clone(), fallback),
    );
    if let Some(marked) = underlined {
        marked.underline(ui, r, slot, &galley, MnemonicLineHost::Control);
    }
    egui::InnerResponse::new(inner, shown.response)
}

/// [`titled`] where the title stands on top of the frame (`TitlePlacement::Above`): the frame
/// begins `group_box.title_padding`'s bottom under the title's line, over it where that is
/// negative, the title its left or right from the frame's side; the contents keep the container's
/// padding. Where the theme states no such padding, the title is as far from the side as the
/// contents, and egui's own item spacing above the frame.
fn above<R>(
    ui: &mut egui::Ui,
    (atlas, r): (&ThemeAtlas, &ResolvedTheme),
    frame: egui::Frame,
    title: Title<'_>,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> egui::InnerResponse<R> {
    let (margin, outer) = (frame.total_margin(), frame.outer_margin);
    let between = ui.spacing().item_spacing.y;
    let stated = r.group_box.title_padding.and_then(|p| {
        let below = Some(p.bottom).filter(|below| below.is_finite())?;
        Some([scope::length(p.left)?, scope::length(p.right)?, below])
    });
    let [left, right, below] = stated.unwrap_or([
        margin.left - outer.leftf(),
        margin.right - outer.rightf(),
        between,
    ]);
    let style = r.group_box.title(state_of(ui));
    let layout = *ui.layout();
    let keep = kept(r);
    ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
        let sides = left + right + outer.sum().x;
        let widest = (ui.available_width() - sides).max(0.0);
        let (galley, underlined) = lettered(ui, (atlas, r), &style, title, (widest, keep));
        let size = galley.size();
        ui.spacing_mut().item_spacing.y = 0.0;
        let (line, response) =
            ui.allocate_exact_size(egui::vec2(size.x + sides, size.y), egui::Sense::hover());
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::Label, ui.is_enabled(), galley.text())
        });
        ui.add_space(below);
        ui.spacing_mut().item_spacing.y = between;
        let boxed = frame.show(ui, |ui| {
            ui.set_min_width((size.x + sides - margin.sum().x).max(0.0));
            ui.with_layout(layout, add).inner
        });
        let across = crate::vectors::within(boxed.response.rect, outer).x_range();
        let (from, to) = (across.min + left, across.max - right);
        let x = match keep {
            Keep::Left => from,
            Keep::Right => to - size.x,
            Keep::Centre => 0.5 * (from + to - size.x),
        };
        let y = text::centred(ui.ctx(), &galley, line.center().y, Some(&style));
        // over the frame, which a title can reach over
        let slot = ui.painter().add(egui::epaint::TextShape::new(
            egui::pos2(x, y),
            galley.clone(),
            ui.visuals().text_color(),
        ));
        if let Some(marked) = underlined {
            marked.underline(ui, r, slot, &galley, MnemonicLineHost::Control);
        }
        boxed.inner
    })
}

/// The state a title in `ui` is asked in.
fn state_of(ui: &egui::Ui) -> WidgetState {
    if ui.is_enabled() {
        WidgetState::NONE
    } else {
        WidgetState::DISABLED
    }
}

/// Where the title stands on the screen, which it keeps where its pieces are shaped apart (K638).
fn kept(r: &ResolvedTheme) -> Keep {
    let rtl = r.context.direction == Direction::Rtl;
    match (Side::of(r, &mut Vec::new()), rtl) {
        (Side::Start, false) | (Side::End, true) => Keep::Left,
        (Side::End, false) | (Side::Start, true) => Keep::Right,
        (Side::Center, _) => Keep::Centre,
    }
}

/// `title` in `style` on one line at most `widest` long, and its marks where their line is shown.
fn lettered(
    ui: &egui::Ui,
    (atlas, r): (&ThemeAtlas, &ResolvedTheme),
    style: &TextStyle,
    title: Title<'_>,
    (widest, keep): (f32, Keep),
) -> (Arc<egui::Galley>, Option<Marked>) {
    match title {
        Title::Plain(title) => {
            let words = text::rich(ui, atlas, style, title);
            (text::line(ui, words, widest), None)
        }
        Title::Marked(title) => {
            let marked = Marked::new(text::rich(ui, atlas, style, title));
            let line = mnemonic::line_shown(ui, r);
            let whole = marked.galley(ui, r, egui::FontSelection::Default, line, keep);
            let galley = if whole.size().x > widest {
                let words = text::rich(ui, atlas, style, marked.shown());
                text::line(ui, words, widest)
            } else {
                whole
            };
            (galley, line.then_some(marked))
        }
    }
}

/// What the group box of the theme `r` states that this version does not draw: a `title_align` or
/// a `title_placement` it does not know, a disabled box's fill of gradients alone.
pub(crate) fn noted(r: &ResolvedTheme, unmapped: &mut Vec<Note>) {
    let _ = Side::of(r, unmapped);
    if !matches!(
        r.group_box.title_placement,
        None | Some(TitlePlacement::Inside | TitlePlacement::Above)
    ) {
        unmapped.push(Note::unmapped("group_box.title_placement"));
    }
    let container = r.group_box.container(WidgetState::DISABLED);
    let _ = reads::fill(&container, "group_box.container(DISABLED).fill", unmapped);
}
