//! A small part laid in the box of another by its own size and margin: the
//! bar at the start of a selected row, the line along a segment's bottom,
//! the dot in a slider's handle or in a radio button's circle.

use iced_core::{Color, Rectangle};
use native_theme::{Edges, Paint, PartStated, PartStyle, WidgetState};

use super::pixels::{whole_rows, whole_span};
use super::{Look, paint_part};
use crate::Mapped;
use crate::fade::{PartFade, PartMoves};

/// The part, its least size and its distance from the box's edges.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Bar {
    look: Look,
    size: [Option<f32>; 2],
    margin: Edges,
    /// Whether the margin above and the one below are stated.
    placed: [bool; 2],
}

impl Bar {
    /// The part at `home`; `None` where it states no fill.
    ///
    /// # Errors
    ///
    /// [`crate::Unmapped`] where the painter cannot draw it ([`Look::of`]).
    pub(crate) fn of(part: &PartStyle, home: &'static str) -> Mapped<Option<Self>> {
        if !part.stated.contains(PartStated::FILL) || matches!(part.fill, Paint::None) {
            return Ok(None);
        }
        let length = |side: f32| if side.is_finite() { side } else { 0.0 };
        Ok(Some(Self {
            look: Look::of(part, home, None)?,
            size: (part.min_size).map(|size| size.filter(|s| s.is_finite() && *s > 0.0)),
            margin: Edges {
                top: length(part.margin.top),
                right: length(part.margin.right),
                bottom: length(part.margin.bottom),
                left: length(part.margin.left),
            },
            placed: [PartStated::MARGIN_TOP, PartStated::MARGIN_BOTTOM]
                .map(|side| part.stated.contains(side)),
        }))
    }

    /// A part painted in `look`, `side` wide and high, with no margin.
    pub(crate) fn square(look: Look, side: f32) -> Self {
        Self {
            look,
            size: [Some(side); 2],
            margin: Edges::ZERO,
            placed: [false; 2],
        }
    }

    /// What it is painted in.
    pub(crate) fn look(&self) -> &Look {
        &self.look
    }

    /// Its width, 0 where none is stated.
    pub(crate) fn width(&self) -> f32 {
        let [width, _] = self.size;
        width.unwrap_or_default()
    }

    /// This bar painted in `look`.
    pub(crate) fn in_look(&self, look: Look) -> Self {
        Self {
            look,
            ..self.clone()
        }
    }

    /// This bar at `state` as `fade` shows it on its way there by `moves`,
    /// `bar` giving it at any state: its look, its size and its corners; one
    /// without a size there, as large as at `state`.
    pub(crate) fn on_its_way(
        self,
        fade: &PartFade,
        moves: Option<&PartMoves>,
        state: WidgetState,
        bar: impl Fn(WidgetState) -> Option<Self>,
    ) -> Self {
        let cleared = || self.look.clone().cleared();
        let look = fade.look(moves, state, |at| {
            bar(at).map_or_else(cleared, |bar| bar.look)
        });
        let Some(look) = look else {
            return self;
        };
        let length = |own: f32, of: &dyn Fn(Self) -> Option<f32>| {
            fade.length(moves, state, |at| bar(at).and_then(of).unwrap_or(own))
                .unwrap_or(own)
        };
        let [width, height] = self.size;
        let size = [
            width.map(|own| length(own, &|bar| bar.size[0])),
            height.map(|own| length(own, &|bar| bar.size[1])),
        ];
        let [top_left, top_right, bottom_right, bottom_left] = self.look.radii();
        let radii = [
            length(top_left, &|bar| Some(bar.look.radii()[0])),
            length(top_right, &|bar| Some(bar.look.radii()[1])),
            length(bottom_right, &|bar| Some(bar.look.radii()[2])),
            length(bottom_left, &|bar| Some(bar.look.radii()[3])),
        ];
        Self {
            look: look.with_radii(radii),
            size,
            ..self
        }
    }

    /// This bar drawn at `opacity` ([`Look::at_opacity`]).
    pub(crate) fn at_opacity(self, opacity: f32) -> Self {
        Self {
            look: self.look.at_opacity(opacity),
            ..self
        }
    }

    /// This bar, a disabled part's, faded as one with what it lies on over
    /// the window's colour `backdrop` where it is drawn as the enabled one's
    /// `rest`; else as the theme states it.
    pub(crate) fn dimmed(self, rest: Option<&Self>, backdrop: Color, opacity: f32) -> Self {
        if rest == Some(&self) {
            Self {
                look: self.look.faded_in_group(backdrop, opacity),
                ..self
            }
        } else {
            self
        }
    }

    /// Its box along the bottom of `part`: centred across it, as wide as it
    /// less the margin where no width is stated, the margin below it. `None`
    /// where no height is stated or no room is left.
    pub(crate) fn along_bottom(&self, part: Rectangle) -> Option<Rectangle> {
        let [width, height] = self.size;
        let height = height?;
        let (x, width) = match width {
            Some(width) => (part.x + (part.width - width) / 2.0, width),
            None => (
                part.x + self.margin.left,
                part.width - self.margin.left - self.margin.right,
            ),
        };
        let y = part.y + part.height - self.margin.bottom - height;
        let (y, height) = whole_rows((y, height), true);
        shown(Rectangle {
            x,
            y,
            width,
            height,
        })
    }

    /// Its box at the start of `row`, the left end, the right one from right
    /// to left (`rtl`), that side's margin away from it: a resolved margin
    /// is mirrored already. Centred in the row's
    /// height, less the margins, unless one alone of the two is stated,
    /// which then places it from its edge. Where no height is stated, as high
    /// as the room. `None` where no width is stated or no room is left.
    pub(crate) fn beside(&self, row: Rectangle, rtl: bool) -> Option<Rectangle> {
        let [width, height] = self.size;
        let width = width?;
        let Edges {
            top,
            right,
            bottom,
            left,
        } = self.margin;
        let room = row.height - top - bottom;
        let (y, height) = match (height, self.placed) {
            (None, _) => (row.y + top, room),
            (Some(height), [true, false]) => whole_rows((row.y + top, height), false),
            (Some(height), [false, true]) => {
                whole_rows((row.y + row.height - bottom - height, height), true)
            }
            (Some(height), _) => whole_rows((row.y + top + (room - height) / 2.0, height), false),
        };
        let x = if rtl {
            row.x + row.width - right - width
        } else {
            row.x + left
        };
        let (x, width) = whole_span((x, width), rtl);
        shown(Rectangle {
            x,
            y,
            width,
            height,
        })
    }

    /// Its box in the middle of `part`; `None` where a dimension is not
    /// stated.
    pub(crate) fn centred(&self, part: Rectangle) -> Option<Rectangle> {
        Self::in_middle(self.size, part)
    }

    /// [`Self::centred`] with its width and height changed about.
    pub(crate) fn centred_turned(&self, part: Rectangle) -> Option<Rectangle> {
        let [width, height] = self.size;
        Self::in_middle([height, width], part)
    }

    fn in_middle(size: [Option<f32>; 2], part: Rectangle) -> Option<Rectangle> {
        let [Some(width), Some(height)] = size else {
            return None;
        };
        let (x, width) = whole_span((part.x + (part.width - width) / 2.0, width), false);
        let (y, height) = whole_rows((part.y + (part.height - height) / 2.0, height), false);
        shown(Rectangle {
            x,
            y,
            width,
            height,
        })
    }

    /// Draws it in `bounds`.
    pub(crate) fn paint<Renderer: iced_core::Renderer>(
        &self,
        renderer: &mut Renderer,
        bounds: Option<Rectangle>,
    ) {
        if let Some(bounds) = bounds {
            paint_part(renderer, bounds, &self.look);
        }
    }
}

/// `bounds` where it has an area.
fn shown(bounds: Rectangle) -> Option<Rectangle> {
    (bounds.width > 0.0 && bounds.height > 0.0).then_some(bounds)
}

#[cfg(test)]
mod tests {
    use native_theme::Color as ModelColor;

    use super::*;

    const ROW: Rectangle = Rectangle {
        x: 10.0,
        y: 20.0,
        width: 100.0,
        height: 30.0,
    };

    fn part(size: [Option<f32>; 2], margin: Edges, stated: PartStated) -> PartStyle {
        let mut part = PartStyle::default();
        part.fill = Paint::Solid(ModelColor::new(1.0, 0.0, 0.0, 1.0));
        part.min_size = size;
        part.margin = margin;
        part.stated = stated | PartStated::FILL;
        part
    }

    fn bar(size: [Option<f32>; 2], margin: Edges, stated: PartStated) -> Result<Bar, String> {
        Bar::of(&part(size, margin, stated), "test")
            .map_err(|error| format!("{error:?}"))?
            .ok_or_else(|| "no bar".to_owned())
    }

    fn rect(x: f32, y: f32, width: f32, height: f32) -> Option<Rectangle> {
        Some(Rectangle {
            x,
            y,
            width,
            height,
        })
    }

    /// WinUI's selection bar, 3 by 16: in the row's middle at its start, at
    /// the other end from right to left. Left out of the mirror it stood at
    /// the text's end.
    #[test]
    fn a_bar_stands_at_the_rows_start() -> Result<(), String> {
        let margin = Edges {
            left: 4.0,
            right: 1.0,
            ..Edges::ZERO
        };
        let sides = PartStated::MARGIN_LEFT | PartStated::MARGIN_RIGHT;
        let side = bar([Some(3.0), Some(16.0)], margin, sides)?;
        assert_eq!(side.beside(ROW, false), rect(14.0, 27.0, 3.0, 16.0));
        assert_eq!(side.beside(ROW, true), rect(106.0, 27.0, 3.0, 16.0));
        Ok(())
    }

    /// A margin above or below alone places the bar from that edge, both
    /// without a height stretch it between them.
    #[test]
    fn a_stated_margin_places_the_bar() -> Result<(), String> {
        let margin = Edges {
            top: 5.0,
            ..Edges::ZERO
        };
        let top = bar([Some(3.0), Some(16.0)], margin, PartStated::MARGIN_TOP)?;
        assert_eq!(top.beside(ROW, false), rect(10.0, 25.0, 3.0, 16.0));
        let margin = Edges {
            top: 5.0,
            bottom: 7.0,
            ..Edges::ZERO
        };
        let both = PartStated::MARGIN_TOP | PartStated::MARGIN_BOTTOM;
        let stretched = bar([Some(3.0), None], margin, both)?;
        assert_eq!(stretched.beside(ROW, false), rect(10.0, 25.0, 3.0, 18.0));
        Ok(())
    }

    /// WinUI's pill under a segment, 16 by 3, 1 above its bottom; without a
    /// width it runs the segment's whole width less the margin.
    #[test]
    fn a_line_runs_along_the_bottom() -> Result<(), String> {
        let margin = Edges {
            left: 2.0,
            right: 6.0,
            bottom: 1.0,
            ..Edges::ZERO
        };
        let pill = bar([Some(16.0), Some(3.0)], margin, PartStated::MARGIN_BOTTOM)?;
        assert_eq!(pill.along_bottom(ROW), rect(52.0, 46.0, 16.0, 3.0));
        let whole = bar([None, Some(3.0)], margin, PartStated::MARGIN_BOTTOM)?;
        assert_eq!(whole.along_bottom(ROW), rect(12.0, 46.0, 92.0, 3.0));
        let none = bar([None, None], margin, PartStated::MARGIN_BOTTOM)?;
        assert_eq!(none.along_bottom(ROW), None);
        Ok(())
    }

    /// A part that states no fill, or none, is no bar.
    #[test]
    fn a_silent_part_is_no_bar() -> Result<(), String> {
        let mut silent = part([Some(3.0), Some(16.0)], Edges::ZERO, PartStated::FILL);
        silent.fill = Paint::None;
        let drawn = |part: &PartStyle| Bar::of(part, "test").map_err(|e| format!("{e:?}"));
        assert_eq!(drawn(&silent)?, None);
        assert_eq!(drawn(&PartStyle::default())?, None);
        Ok(())
    }
}
