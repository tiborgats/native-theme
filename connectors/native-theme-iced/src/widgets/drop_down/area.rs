//! The box behind a combo box's arrow, `combo_box.arrow_area`.

use iced_core::{Color, Rectangle};
use native_theme::{PartStated, PartStyle};

use crate::Mapped;
use crate::paint::pixels::{whole_rows, whole_span};
use crate::paint::{Look, paint_part};

/// The box in one state.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ArrowArea {
    look: Look,
    size: [Option<f32>; 2],
    /// The room it leaves in the arrow's column, at its leading and its
    /// trailing side.
    beside: [f32; 2],
}

impl ArrowArea {
    /// The box of `part`; `None` where it states neither a size, a fill nor
    /// a line, and the arrow stands in the middle of its column.
    ///
    /// # Errors
    ///
    /// [`crate::Unmapped`] where the painter cannot draw it.
    pub(super) fn of(part: &PartStyle) -> Mapped<Option<Self>> {
        let size = (part.min_size).map(|side| side.filter(|s| s.is_finite() && *s > 0.0));
        let drawn = PartStated::FILL | PartStated::STROKE;
        if size == [None; 2] && !part.stated.intersects(drawn) {
            return Ok(None);
        }
        let room = |side: f32| if side.is_finite() { side } else { 0.0 };
        Ok(Some(Self {
            look: Look::of(part, "combo_box.arrow_area(..)", None)?,
            size,
            beside: [room(part.margin.left), room(part.margin.right)],
        }))
    }

    /// This box, a disabled combo box's, faded by `opacity` as one with the
    /// field over `backdrop` where it is drawn as the enabled one's `rest`;
    /// else as the theme states it.
    pub(super) fn dimmed(self, rest: Option<&Self>, backdrop: Color, opacity: f32) -> Self {
        if rest == Some(&self) {
            Self {
                look: self.look.faded_in_group(backdrop, opacity),
                ..self
            }
        } else {
            self
        }
    }

    /// Where it stands in `column`, as high as the field, from right to left
    /// where `rtl`: in the middle of the field's height and of what its room
    /// at the sides leaves of the column, which it fills along an axis it
    /// states no size on.
    fn within(&self, column: Rectangle, rtl: bool) -> Rectangle {
        let [leading, trailing] = self.beside;
        let left = if rtl { trailing } else { leading };
        let room = (column.width - leading - trailing).max(0.0);
        let [width, height] = self.size;
        let (x, width) = match width {
            Some(width) => whole_span((column.x + left + (room - width) / 2.0, width), false),
            None => (column.x + left, room),
        };
        let (y, height) = match height {
            Some(height) => whole_rows((column.y + (column.height - height) / 2.0, height), false),
            None => (column.y, column.height),
        };
        Rectangle {
            x,
            y,
            width,
            height,
        }
    }

    /// Draws the box in `column`, and the column moved along the field so
    /// that its middle is the box's, where the arrow stands.
    pub(crate) fn paint<Renderer: iced_core::Renderer>(
        &self,
        renderer: &mut Renderer,
        column: Rectangle,
        rtl: bool,
    ) -> Rectangle {
        let bounds = self.within(column, rtl);
        if bounds.width > 0.0 && bounds.height > 0.0 {
            paint_part(renderer, bounds, &self.look);
        }
        Rectangle {
            x: bounds.center_x() - column.width / 2.0,
            ..column
        }
    }
}

#[cfg(test)]
mod tests {
    use iced_core::{Background, Length, Size};
    use native_theme::{
        ComboBoxRule, Corners, Edges, Paint, PartPatch, Preset, ResolvedTheme, Theme, ThemeContext,
        ThemePatch, WidgetState,
    };

    use super::*;
    use crate::paint::tests::Recorder;
    use crate::widgets::text_field::tests::{El, TestResult, Window};
    use crate::widgets::{ComboBox, DropDown};

    const RED: native_theme::Color = native_theme::Color::rgb(1.0, 0.0, 0.0);
    const COLUMN: Rectangle = Rectangle {
        x: 100.0,
        y: 10.0,
        width: 24.0,
        height: 24.0,
    };

    fn boxed(size: [Option<f32>; 2], margin: Edges) -> PartPatch {
        PartPatch::new()
            .fill(Paint::solid(RED))
            .min_size(size)
            .margin(margin)
            .corners(Corners::uniform(0.0))
    }

    fn theme(part: PartPatch) -> ResolvedTheme {
        Theme::preset(Preset::Adwaita)
            .with_patch(ThemePatch::new().combo_box(ComboBoxRule::new().arrow_area(part)))
            .resolve(&ThemeContext::light())
    }

    /// macOS's button behind the arrow of a pop-up: centred in the field's
    /// height and in what its margin leaves of the column, mirrored from
    /// right to left, the arrow in its middle. One with a fill alone fills
    /// the column. Centred in the column alone it would stand 1 off.
    #[test]
    fn the_box_stands_in_its_columns_room() -> TestResult {
        let margin = Edges {
            right: 2.0,
            ..Edges::ZERO
        };
        for (size, rtl, want) in [
            ([Some(16.0); 2], false, (103.0, 14.0, 16.0, 16.0)),
            ([Some(16.0); 2], true, (105.0, 14.0, 16.0, 16.0)),
            ([None; 2], false, (100.0, 10.0, 22.0, 24.0)),
        ] {
            let part = theme(boxed(size, margin))
                .combo_box
                .arrow_area(WidgetState::NONE);
            let area = ArrowArea::of(&part)?.ok_or("no box")?;
            let mut recorder = Recorder::default();
            let moved = area.paint(&mut recorder, COLUMN, rtl);
            let [(quad, Background::Color(color))] = &recorder.0[..] else {
                return Err(format!("{} quads", recorder.0.len()).into());
            };
            assert_eq!(*color, crate::to_color(RED));
            let b = quad.bounds;
            assert_eq!((b.x, b.y, b.width, b.height), want, "rtl {rtl}");
            assert_eq!(moved.center(), b.center(), "rtl {rtl}");
            assert_eq!(moved.size(), COLUMN.size());
        }
        Ok(())
    }

    /// A pop-up button's own arrow (macOS's two chevrons) is its alone: an
    /// editable combo box beside it keeps the theme's. A theme that states
    /// none draws both with the theme's.
    #[test]
    fn a_pop_ups_own_arrow_is_not_the_editable_ones() -> TestResult {
        let mut r = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
        assert!(r.combo_box.chevron_shape.is_none());
        let all = vec!["One".to_owned()];
        let shots = |r: &ResolvedTheme| -> Result<[Vec<u8>; 2], Box<dyn std::error::Error>> {
            let plain = DropDown::new(r, &all, None, |_| ())?;
            let editable = ComboBox::new(r, &all, "", |_| ())?.on_input(|_| ());
            let size = Size::new(200.0, 60.0);
            Ok([
                Window::new(plain.into(), size)?.shot(1.0),
                Window::new(editable.into(), size)?.shot(1.0),
            ])
        };
        let [plain, editable] = shots(&r)?;
        r.combo_box.chevron_shape = r.marks.check.clone();
        let [own, same] = shots(&r)?;
        assert!(plain != own, "the pop-up's arrow is still the theme's");
        assert!(editable == same, "the editable box's arrow changed");
        Ok(())
    }

    /// The columns of `element`'s middle row that are red.
    fn red(element: El<'_>) -> Result<Vec<u32>, String> {
        let size = Size::new(200.0, 60.0);
        let mut window = Window::new(element, size)?;
        let shot = window.shot(1.0);
        let pixel = |x, y| window.pixel(&shot, 1.0, x, y) == Some([255, 0, 0]);
        let row = (0..60)
            .max_by_key(|y| (0..200).filter(|x| pixel(*x, *y)).count())
            .unwrap_or_default();
        Ok((0..200).filter(|x| pixel(*x, row)).collect())
    }

    /// A plain and an editable combo box both draw the box, 20 wide, in the
    /// arrow's column; neither draws one where the theme states none.
    #[test]
    fn both_combo_boxes_draw_the_box() -> TestResult {
        let silent = Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
        let stated = theme(boxed([Some(20.0); 2], Edges::ZERO));
        let all = vec!["One".to_owned(), "Two".to_owned()];
        for (r, width) in [(&stated, 20), (&silent, 0)] {
            let plain = DropDown::new(r, &all, None, |_| ())?.width(Length::Fixed(150.0));
            let editable = ComboBox::new(r, &all, "", |_| ())?
                .on_input(|_| ())
                .width(Length::Fixed(150.0));
            for (what, element) in [("plain", El::from(plain)), ("editable", El::from(editable))] {
                let columns = red(element)?;
                let spans = match (columns.first(), columns.last()) {
                    (Some(first), Some(last)) => last - first + 1,
                    _ => 0,
                };
                assert_eq!(spans, width, "{what}: {columns:?}");
            }
        }
        Ok(())
    }
}
