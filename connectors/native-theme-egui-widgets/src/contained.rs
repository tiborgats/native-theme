//! A check box or a radio button in the room its `container` states (kde-more.md K183): the
//! padding round its indicator and its label, and its least size. egui's own hold none, so egui's
//! layout of the two is made here with that room in its frame, the whole of it the control's.

use native_theme_egui::native_theme::{
    Direction, FocusKind, PartStated, PartStyle, ResolvedTheme, TextStated, TextStyle, WidgetState,
};
use native_theme_egui::{egui, padding_of};

use crate::scope;

/// The room a `container` states.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Room {
    margin: egui::Margin,
    least: egui::Vec2,
    /// The label's line, where stated.
    line: Option<f32>,
}

impl Room {
    /// The room `container` at its base states of `r`, round a label of `label`; `None` where it
    /// states neither a padding nor a least size. From right to left the theme states the sides
    /// for an indicator at the right; the control is laid from the left with the sides swapped
    /// and then mirrored as a whole, so each side ends where the theme states it.
    pub(crate) fn of(r: &ResolvedTheme, container: &PartStyle, label: &TextStyle) -> Option<Self> {
        let padding = padding_of(container);
        let least = container.min_size;
        if padding.iter().chain(&least).all(Option::is_none) {
            return None;
        }
        let [top, right, bottom, left] =
            padding.map(|side| side.and_then(scope::length).unwrap_or_default());
        let (left, right) = if r.context.direction == Direction::Rtl {
            (right, left)
        } else {
            (left, right)
        };
        let [width, height] = least.map(|side| side.and_then(scope::length).unwrap_or_default());
        Some(Self {
            margin: egui::Margin::from(egui::epaint::MarginF32 {
                left,
                right,
                top,
                bottom,
            }),
            least: egui::vec2(width, height),
            line: label
                .stated
                .contains(TextStated::LINE_HEIGHT)
                .then(|| scope::length(label.line_height))
                .flatten(),
        })
    }

    /// The padding.
    pub(crate) fn margin(self) -> egui::epaint::MarginF32 {
        self.margin.into()
    }

    /// `atoms`, the label, after an indicator `side` wide and high, laid out as `style` lays them
    /// in this room and added to `ui`: as high as a label of one line by its stated line. The
    /// indicator is the caller's to paint.
    pub(crate) fn add(
        self,
        ui: &mut egui::Ui,
        mut atoms: egui::Atoms<'_>,
        side: f32,
        mut style: egui::widget_style::AtomLayoutStyle,
    ) -> egui::Response {
        let Self {
            mut margin,
            mut least,
            line,
        } = self;
        let unlabelled = |atom: &egui::Atom<'_>| match &atom.kind {
            egui::AtomKind::Empty => true,
            egui::AtomKind::Text(text) => text.is_empty(),
            _ => false,
        };
        if atoms.iter().all(unlabelled) {
            // no gap before an empty label; the least width is room after the indicator, which
            // stays where it is with one
            atoms = egui::Atoms::default();
            let free = least.x - side - margin.sum().x;
            margin.right = margin
                .right
                .saturating_add(egui::Margin::from(free.max(0.0)).right);
        } else if let Some(line) = line {
            least.y = least.y.max(line + margin.sum().y);
            // the text egui would make shrink, as it picks it (`ContainerAtom::measure`), which
            // it can no longer find once laid by a closure
            if ui.wrap_mode() != egui::TextWrapMode::Extend
                && !atoms.any_shrink()
                && let Some(first) = atoms
                    .iter_mut()
                    .find(|atom| matches!(atom.kind, egui::AtomKind::Text(_)))
            {
                first.shrink = true;
            }
            atoms.map_kind(|kind| match kind {
                egui::AtomKind::Text(text) => in_line(text, line),
                kind => kind,
            });
        }
        atoms.push_left(egui::Atom::custom(
            egui::IdSalt::new("contained indicator"),
            egui::Vec2::splat(side),
        ));
        let inner = &mut style.frame.inner_margin;
        inner.left = inner.left.saturating_add(margin.left);
        inner.right = inner.right.saturating_add(margin.right);
        inner.top = inner.top.saturating_add(margin.top);
        inner.bottom = inner.bottom.saturating_add(margin.bottom);
        style.min_size = least;
        let layout = egui::WidgetAtom::new(atoms).sense(egui::Sense::click());
        style.apply(layout).show(ui).response
    }
}

/// `text` laid as egui lays a text atom, its row as high as `line`, the stated line, where it
/// takes one row: egui lays a row's height on whole device pixels (`epaint-0.38.0`
/// `text/text_layout.rs`, `galley_from_rows`), which below 1 makes it taller than its line,
/// where Qt keeps the control its logical height at every scale (kde-more.md K718: a check box
/// 22 high at 1 to 0.5). A text of several rows is laid as egui lays it.
fn in_line<'a>(text: egui::WidgetText, line: f32) -> egui::AtomKind<'a> {
    egui::AtomKind::closure(move |ui, args| {
        let egui::IntoSizedResult {
            intrinsic_size,
            sized,
        } = egui::AtomKind::Text(text).into_sized(ui, args);
        match sized {
            egui::SizedAtomKind::Text(mut galley) if galley.rows.len() == 1 => {
                let laid = std::sync::Arc::make_mut(&mut galley);
                laid.rect.max.y = laid.rect.min.y + line;
                egui::IntoSizedResult {
                    intrinsic_size: egui::vec2(intrinsic_size.x, line),
                    sized: egui::SizedAtomKind::Text(galley),
                }
            }
            sized => egui::IntoSizedResult {
                intrinsic_size,
                sized,
            },
        }
    })
}

/// Whether the connector's focus ring goes round the indicator of the check box or radio button
/// `id`, chosen where `checked`, and not round the whole of it: where the theme states a ring on
/// the `indicator` and none on the `container`, each asked as the connector asks it, at
/// `FOCUS_VISIBLE` for a focus that followed a key and at `FOCUSED` for one that did not.
pub(crate) fn rings_indicator(
    ctx: &egui::Context,
    id: egui::Id,
    checked: bool,
    container: impl Fn(WidgetState) -> PartStyle,
    indicator: impl Fn(WidgetState) -> PartStyle,
) -> bool {
    let mut state = if native_theme_egui::focus_by_key(ctx, id) {
        WidgetState::FOCUS_VISIBLE
    } else {
        WidgetState::FOCUSED
    };
    if checked {
        state |= WidgetState::CHECKED;
    }
    let states = |part: &PartStyle| part.stated.contains(PartStated::FOCUS);
    let whole = container(state);
    let ringed = whole.focus.as_deref().map(|f| f.kind) == Some(FocusKind::Ring);
    !(states(&whole) && ringed) && states(&indicator(state))
}

/// The indicator `rect`, centred in `control`, a whole number of points below its top, an odd one
/// below the indicator (K183).
pub(crate) fn on_points(rect: egui::Rect, control: egui::Rect) -> egui::Rect {
    let down = rect.top() - control.top();
    rect.translate(egui::vec2(0.0, down.floor() - down))
}
