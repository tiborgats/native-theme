//! [`fade_as_one`]: a disabled control faded as one widget over what lies under it; and
//! `on_fill`, the same for a label or a mark this crate paints on a fill.

use native_theme_egui::egui;
use native_theme_egui::native_theme::{
    IconStated, IconStyle, PartStyle, ResolvedTheme, StyleQuery, TextStyle, WidgetState,
};

use crate::{reads, text};

/// Disables `ui` for a control faded as one widget over `ground`, the colour under it, as a
/// platform that dims by opacity fades it: libadwaita's `filter: Opacity(..)` on the whole
/// widget (`docs/platform-facts.md` §2.1.6), which keeps its colours, so its mark is drawn on
/// its fill and the pair fades over the page. egui fades each shape on its own (`Ui::disable`
/// multiplies the painter's opacity by `disabled_alpha`, `egui/src/ui.rs:497-503`), which would
/// fade a mark over the faded fill. Here each colour the scope's resting cells paint is
/// composed over what lies under it -- the fill over `ground`, the stroke and the mark over the
/// fill, the text over `ground` -- and faded by `disabled_alpha` over `ground`; `ui` is then
/// disabled, and its painter keeps the opacity it had. A widget of this crate added to a
/// disabled `Ui` is faded as one too, by that `Ui`'s `disabled_alpha`
/// ([`crate::check_box::CheckBox`] says where it is by its own).
///
/// Call it inside a role scope's `Disabled` or `SelectedDisabled` cell, in place of
/// `Ui::disable`, for a widget egui paints from those cells (a `Checkbox`, a `RadioButton`).
/// Where `disabled_alpha` is 1 the platform dims by colour alone, and it is `Ui::disable`: the
/// colours stay as stated.
///
/// Every colour the cells hold is faded. A widget of this crate leaves out the parts the theme
/// gives a disabled colour of their own, other than the enabled one: each is drawn in it as
/// stated.
pub fn fade_as_one(ui: &mut egui::Ui, ground: egui::Color32) {
    fade_others(ui, ground, OwnParts::default());
}

/// [`fade_as_one`] of every part but those `own` names.
pub(crate) fn fade_others(ui: &mut egui::Ui, ground: egui::Color32, own: OwnParts) {
    let alpha = ui.visuals().disabled_alpha();
    if alpha >= 1.0 {
        ui.disable();
        return;
    }
    let opacity = ui.opacity();
    fade_cells(ui.visuals_mut(), ground, alpha, own);
    ui.disable();
    ui.set_opacity(opacity);
}

/// The parts of a disabled check box or radio button the theme gives a colour of their own
/// ([`own_disabled`]): each is drawn in it as stated, and the fade dims the others alone.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct OwnParts {
    /// The box's or the circle's fill.
    pub(crate) fill: bool,
    /// Its line.
    pub(crate) line: bool,
    /// The check mark's or the dot's colour.
    pub(crate) mark: bool,
    pub(crate) label: bool,
}

impl OwnParts {
    /// Those of a control at `state`, a disabled one's: `part` its box or circle, `mark` its
    /// mark's colour, `label` its label.
    pub(crate) fn of(
        state: WidgetState,
        part: impl Fn(WidgetState) -> PartStyle,
        mark: impl Fn(WidgetState) -> Option<egui::Color32>,
        label: impl Fn(WidgetState) -> TextStyle,
    ) -> Self {
        let fill = |q| reads::fill_of(&part(q), "indicator.fill").ok().flatten();
        Self {
            fill: own_disabled(state, fill).is_some(),
            line: own_disabled(state, |q| reads::stroke_color_of(&part(q))).is_some(),
            mark: own_disabled(state, mark).is_some(),
            label: own_disabled_label(state, label).is_some(),
        }
    }
}

/// The fade a disabled calling `ui` gave its painter, read before a widget's scope opens:
/// `Ui::disable` multiplied the painter's opacity by `ui`'s `disabled_alpha`
/// (`egui/src/ui.rs:497-502`), as `Ui::add_enabled` does once (`:1588-1592`). Returns that
/// alpha and the opacity before it, which a widget faded as one paints at instead; `None`
/// where `ui` is enabled, or its alpha is not between 0 and 1, which leaves nothing to fade
/// as one. Only one level is undone: a `Ui` disabled twice (a nested
/// `add_enabled_ui(false, ..)`), or restyled after it was disabled, keeps the rest of its fade.
/// egui keeps the painter's opacity alone, not what set it: one the application set itself after
/// it disabled the `Ui` (`Ui::set_opacity`) cannot be told from egui's fade and is divided by the
/// alpha as that is, the opacity before it never more than 1.
pub(crate) fn outer_fade(ui: &egui::Ui) -> Option<(f32, f32)> {
    let alpha = ui.visuals().disabled_alpha();
    let before = || (ui.opacity() / alpha).min(1.0);
    (!ui.is_enabled() && alpha > 0.0 && alpha < 1.0).then(|| (alpha, before()))
}

/// [`fade_others`] inside a scope whose calling `Ui` was disabled already, with its
/// [`outer_fade`]: the scope's cells faded by that `alpha`, which becomes the scope's
/// `disabled_alpha`, and the painter set back to `opacity`.
pub(crate) fn fade_as_one_under(
    ui: &mut egui::Ui,
    (ground, own): (egui::Color32, OwnParts),
    (alpha, opacity): (f32, f32),
) {
    let visuals = ui.visuals_mut();
    fade_cells(visuals, ground, alpha, own);
    visuals.disabled_alpha = alpha;
    ui.set_opacity(opacity);
}

/// The colour a disabled item's label, `label` at `state`, has of its own: that colour is final,
/// and the label takes no fade over it. `None` where it is the resting label's or the enabled
/// one's of the same state, or where none is stated: the fade is then what dims it
/// (`docs/platform-facts.md` §2.1.6: a platform dims by one of the two).
pub(crate) fn own_disabled_label(
    state: WidgetState,
    label: impl Fn(WidgetState) -> TextStyle,
) -> Option<egui::Color32> {
    own_disabled(state, |q| reads::text_color_of(&label(q)))
}

/// [`own_disabled_label`] of any part's colour, `color` at `state`: a fill's or a line's too.
pub(crate) fn own_disabled(
    state: WidgetState,
    color: impl Fn(WidgetState) -> Option<egui::Color32>,
) -> Option<egui::Color32> {
    let enabled = state.difference(WidgetState::DISABLED);
    color(state).filter(|&own| {
        [WidgetState::NONE, enabled]
            .into_iter()
            .all(|q| color(q) != Some(own))
    })
}

/// Whether the theme dims a disabled item's icon, `icon` at `state`, itself, by a colour, an
/// opacity or its greys: the icon then takes no fade over it. Decided apart from the label's
/// ([`own_disabled_label`]).
pub(crate) fn own_disabled_icon(
    state: WidgetState,
    icon: impl Fn(WidgetState) -> IconStyle,
) -> bool {
    let look = |q| {
        let i = icon(q);
        let mode = i.stated.contains(IconStated::RENDERING_MODE);
        let mode = mode.then_some(i.rendering_mode);
        let opacity = reads::at_icon_opacity(egui::Color32::WHITE, &i);
        (reads::icon(&i), opacity, mode)
    };
    let (own, enabled) = (look(state), state.difference(WidgetState::DISABLED));
    own != look(WidgetState::NONE) && own != look(enabled)
}

/// `add`, a part of a disabled row with a disabled look of its own, painted in `ui` at the
/// opacity `ui` had before the fade its [`outer_fade`] `taken` tells; where `taken` is `None`
/// at the opacity `ui` has.
pub(crate) fn unfaded<R>(
    ui: &mut egui::Ui,
    taken: Option<(f32, f32)>,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    let opacity = ui.opacity();
    if let Some((_, before)) = taken {
        ui.set_opacity(before);
    }
    let shown = add(ui);
    ui.set_opacity(opacity);
    shown
}

/// The colour a disabled part is painted in, which the opacity then fades, and the one it shows
/// instead of that, final: the same one where it is a disabled colour of its own ([`own`]),
/// [`on_fill`]'s where it fades with the fill under it.
pub(crate) type Shown = (egui::Color32, egui::Color32);

/// `color`, a disabled part's own ([`own_disabled`]), shown as it is.
pub(crate) fn own(color: egui::Color32) -> Shown {
    (color, color)
}

/// A label or a mark in one colour, `mark`, on the fill `fill` of the part it stands on, where
/// the opacity `alpha` of a disabled `Ui` dims the two: a platform that dims by opacity fades
/// the finished widget (libadwaita's `filter: Opacity(..)`, `docs/platform-facts.md` §2.1.6), so
/// the mark shows `mark` over the fill, faded over `ground`, the colour under that part, not
/// `mark` at the opacity over the faded fill, as egui's painter lays it: white on adwaita's
/// accent would be as pale on it as on a page of its half colour. The one place that rule stands
/// for what this crate paints by itself; [`fade_as_one`] is the same for a control egui paints
/// from its cells.
///
/// `None`, and egui's fade stands, on a fill that is not opaque, where nothing dims, and where no
/// colour under the part is known. A fill or a mark with a disabled colour of its own
/// ([`own_disabled`]) is not dimmed: the caller does not ask for it.
pub(crate) fn on_fill(
    ground: Option<egui::Color32>,
    fill: egui::Color32,
    mark: egui::Color32,
    alpha: f32,
) -> Option<Shown> {
    let ground = ground.filter(|_| alpha < 1.0 && fill.is_opaque())?;
    Some((mark, faded(ground, fill.blend(mark), alpha)))
}

/// The opaque colour under a part: `r`'s window background with `frames` over it, the fills of
/// the frames round the part as the theme states them, no fade in them (a `Ui`'s
/// `stack().bg_color()`); `None` where that is not opaque.
pub(crate) fn ground_of(r: &ResolvedTheme, frames: egui::Color32) -> Option<egui::Color32> {
    let ground = reads::window_background(r).map_or(frames, |window| window.blend(frames));
    ground.is_opaque().then_some(ground)
}

/// The colour of a mark beside a disabled label in the colour `label`, where nothing dims the two
/// (`alpha` 1) and the theme gives the label its disabled text, `colors.disabled_text`
/// (`native_theme_egui::disabled_label`): the label's, where no rule for `DISABLED` colours the
/// mark, `icon` as asked, which would leave it the enabled one. `None` elsewhere.
pub(crate) fn beside_label(
    r: &ResolvedTheme,
    state: WidgetState,
    alpha: f32,
    label: egui::Color32,
    icon: impl Fn(StyleQuery) -> IconStyle,
) -> Option<egui::Color32> {
    let greyed = state.contains(WidgetState::DISABLED)
        && alpha >= 1.0
        && label == reads::to_color32(r.colors.disabled_text);
    let ruled = icon(StyleQuery::new(state).asking(WidgetState::DISABLED)).from_state;
    (greyed && !ruled.contains(IconStated::COLOR)).then_some(label)
}

/// Takes the fade back from the parts of a disabled row that do not take it by themselves, in
/// the shapes painted on `painter`'s layer from `first` on at the opacity `faded`, which would be
/// `before` without it: the text in the colour `label` ([`own_disabled_label`], [`on_fill`]) and
/// the images in one of the tints `pictures` ([`own_disabled_icon`]). Every other shape keeps it,
/// a text in another colour, an image, a fill and a line. For what is painted by the application
/// or by an egui widget as a whole, whose painter fades every part alike; [`unfaded`] is for a
/// part painted by itself.
pub(crate) fn lift(
    painter: &egui::Painter,
    first: egui::layers::ShapeIdx,
    (faded, before): (f32, f32),
    label: Option<Shown>,
    pictures: &[Shown],
) {
    let back = |(color, shown): Shown| (color.gamma_multiply(faded), shown.gamma_multiply(before));
    let label = label.map(back);
    let pictures: Vec<_> = pictures.iter().copied().map(back).collect();
    if faded == before || (label.is_none() && pictures.is_empty()) {
        return;
    }
    painter.ctx().graphics_mut(|graphics| {
        let list = graphics.entry(painter.layer_id());
        for at in first.0..list.next_idx().0 {
            list.mutate_shape(egui::layers::ShapeIdx(at), |drawn| {
                lift_shape(&mut drawn.shape, label, &pictures);
            });
        }
    });
}

/// [`lift`] of one shape, each colour given as painted and as it is without the fade.
fn lift_shape(
    shape: &mut egui::Shape,
    label: Option<(egui::Color32, egui::Color32)>,
    pictures: &[(egui::Color32, egui::Color32)],
) {
    let picture = |tint: egui::Color32| pictures.iter().copied().find(|(faded, _)| *faded == tint);
    let part = match shape {
        egui::Shape::Vec(shapes) => {
            for shape in shapes {
                lift_shape(shape, label, pictures);
            }
            None
        }
        egui::Shape::Text(_) => label,
        egui::Shape::Rect(rect) if rect.brush.is_some() => picture(rect.fill),
        egui::Shape::Mesh(mesh) => mesh.vertices.first().and_then(|v| picture(v.color)),
        _ => None,
    };
    if let Some((faded, own)) = part {
        egui::epaint::shape_transform::adjust_colors(shape, move |color| {
            if *color == faded {
                *color = own;
            }
        });
    }
}

/// The `Ui` a widget is added to, read before its scope opens: whether it is enabled, and its
/// [`outer_fade`].
#[derive(Clone, Copy, Debug)]
pub(crate) struct Caller {
    enabled: bool,
    fade: Option<(f32, f32)>,
}

impl Caller {
    pub(crate) fn of(ui: &egui::Ui) -> Self {
        Self {
            enabled: ui.is_enabled(),
            fade: outer_fade(ui),
        }
    }

    /// The fade the painter of the widget's scope `ui` took: the scope's own where the widget was
    /// disabled in it, else the calling `Ui`'s, whose `disabled_alpha` need not be the scope's.
    pub(crate) fn taken(self, ui: &egui::Ui) -> Option<(f32, f32)> {
        if self.enabled {
            outer_fade(ui)
        } else {
            self.fade
        }
    }
}

/// [`lift`] for every kind of shape but an image, whose tint may be another part's colour: takes
/// the fade `taken` back from each part of a disabled widget painted in `ui` from `first` on in
/// one of the colours `own`, those the theme gives a disabled part of its own ([`own_disabled`])
/// and those of a mark that fades with its fill ([`on_fill`]).
pub(crate) fn settle<const N: usize>(
    ui: &egui::Ui,
    first: egui::layers::ShapeIdx,
    taken: Option<(f32, f32)>,
    own: [Option<Shown>; N],
) {
    let Some((_, before)) = taken.filter(|_| own.iter().any(Option::is_some)) else {
        return;
    };
    let faded = ui.opacity();
    let back = own
        .map(|own| own.map(|(c, shown)| (c.gamma_multiply(faded), shown.gamma_multiply(before))));
    text::each_shape(ui, first, |shape| {
        if matches!(shape, egui::Shape::Rect(rect) if rect.brush.is_some()) {
            return;
        }
        egui::epaint::shape_transform::adjust_colors(shape, move |color| {
            if let Some((_, own)) = back.iter().flatten().find(|(faded, _)| faded == color) {
                *color = *own;
            }
        });
    });
}

/// `add` in a disabled `ui` whose fade is by `alpha` instead of its own `disabled_alpha`: for a
/// widget that states the opacity of its disabled look itself.
pub(crate) fn refaded<R>(
    ui: &mut egui::Ui,
    alpha: Option<f32>,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    let Some((alpha, (_, before))) = alpha.zip(outer_fade(ui)) else {
        return add(ui);
    };
    let (style, opacity) = (ui.style().clone(), ui.opacity());
    ui.visuals_mut().disabled_alpha = alpha;
    ui.set_opacity(before * alpha);
    let shown = add(ui);
    ui.set_style(style);
    ui.set_opacity(opacity);
    shown
}

/// The resting cells' colours composed over what lies under them and faded by `alpha` over
/// `ground` ([`fade_as_one`]), but for the parts `own` names; what lies on a fill that is not
/// faded fades over that fill.
fn fade_cells(visuals: &mut egui::Visuals, ground: egui::Color32, alpha: f32, own: OwnParts) {
    let fade = |colour: egui::Color32| faded(ground, colour, alpha);
    if own.label != own.mark && visuals.override_text_color.is_none() {
        // egui letters the label in the mark's colour
        visuals.override_text_color = Some(visuals.widgets.inactive.text_color());
    }
    let widgets = &mut visuals.widgets;
    for cell in [&mut widgets.noninteractive, &mut widgets.inactive] {
        let fill = ground.blend(cell.bg_fill);
        let on_fill =
            |colour: &mut egui::Color32| *colour = over(ground, (fill, own.fill), *colour, alpha);
        // a box of no fill shows what lies under it, whatever the caller says that is
        if !own.fill && cell.bg_fill != egui::Color32::TRANSPARENT {
            cell.bg_fill = fade(fill);
        }
        if !own.line {
            on_fill(&mut cell.bg_stroke.color);
        }
        if !own.mark {
            on_fill(&mut cell.fg_stroke.color);
        }
    }
    if !own.label {
        visuals.override_text_color = visuals
            .override_text_color
            .map(|colour| fade(ground.blend(colour)));
    }
}

/// `colour` on `fill`, the opaque colour of the part it lies on, where a disabled control over
/// `ground` is faded by `alpha`: the two fade over `ground` as one, or `colour` alone over `fill`
/// where that is `kept`, a colour the theme gives the disabled part of its own.
pub(crate) fn over(
    ground: egui::Color32,
    (fill, kept): (egui::Color32, bool),
    colour: egui::Color32,
    alpha: f32,
) -> egui::Color32 {
    faded(if kept { fill } else { ground }, fill.blend(colour), alpha)
}

/// A control faded as one widget that a widget of this crate paints, for what lies on one part of
/// it: the colour faded over, the part's colour unfaded, and how much of the control is left.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Faded {
    base: egui::Color32,
    fill: egui::Color32,
    pub(crate) alpha: f32,
}

impl Faded {
    /// For what lies on `ground`, the colour under the control.
    pub(crate) fn over(ground: egui::Color32, alpha: f32) -> Self {
        Self {
            base: ground,
            fill: ground,
            alpha,
        }
    }

    /// `colour` as the faded control shows it: as it is where it is `own`, one the theme gives
    /// the disabled part of its own ([`own_disabled`]).
    pub(crate) fn shown(self, (colour, own): (egui::Color32, bool)) -> egui::Color32 {
        if own {
            return colour;
        }
        faded(self.base, self.fill.blend(colour), self.alpha)
    }

    /// The fade of what lies on `fill`, a part on this one: over that part where its colour is
    /// `own`, as it is not faded itself.
    pub(crate) fn on(self, (fill, own): (egui::Color32, bool)) -> Self {
        let fill = self.fill.blend(fill);
        Self {
            base: if own { fill } else { self.base },
            fill,
            ..self
        }
    }
}

/// An opaque `colour` faded by `alpha` over `ground`: the pixel a control faded as one shows
/// where `colour` is.
pub(crate) fn faded(ground: egui::Color32, colour: egui::Color32, alpha: f32) -> egui::Color32 {
    ground.lerp_to_gamma(colour, alpha)
}
