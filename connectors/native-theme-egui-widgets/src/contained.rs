//! A check box or a radio button in the room its `container` states (kde-more.md K183): the
//! padding round its indicator and its label, and its least size. egui's own hold none, so egui's
//! layout of the two is made here with that room in its frame, the whole of it the control's.

use native_theme_egui::native_theme::{Direction, PartStyle, ResolvedTheme, TextStated, TextStyle};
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

/// The indicator `rect`, centred in `control`, a whole number of points below its top, an odd one
/// below the indicator (K183).
pub(crate) fn on_points(rect: egui::Rect, control: egui::Rect) -> egui::Rect {
    let down = rect.top() - control.top();
    rect.translate(egui::vec2(0.0, down.floor() - down))
}
