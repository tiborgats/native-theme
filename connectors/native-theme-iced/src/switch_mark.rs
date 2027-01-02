//! The marks on a switch's track that tell on and off without colour
//! (`switch.on_mark`, `switch.off_mark`), which no style of iced's toggler
//! holds.

use iced_core::{Color, Rectangle, Size};
use native_theme::{PartStyle, ResolvedTheme, WidgetState};

use crate::Mapped;
use crate::paint::{Look, paint_part_at};
use crate::switch_track::Face;
use crate::toolkit::styles::faded_as_one;

/// One mark in one state.
#[derive(Clone, Debug, PartialEq)]
struct Mark {
    size: Size,
    /// How far it stands from the end of the track it is placed by.
    from_end: f32,
    /// Whether that is the trailing end.
    trailing: bool,
    look: Look,
}

impl Mark {
    /// The mark `part` states at `home`; `None` where it states no size, no
    /// place along the track, or nothing that is drawn.
    fn of(part: &PartStyle, home: &'static str) -> Mapped<Option<Self>> {
        let look = Look::of(part, home, None)?;
        let [Some(width), Some(height)] = part.min_size else {
            return Ok(None);
        };
        let (from_end, trailing) = if part.margin.left > 0.0 {
            (part.margin.left, false)
        } else if part.margin.right > 0.0 {
            (part.margin.right, true)
        } else {
            return Ok(None);
        };
        Ok(look.draws().then_some(Self {
            size: Size::new(width, height),
            from_end,
            trailing,
            look,
        }))
    }

    /// The mark on a disabled switch, `rest` the one at rest, as the track
    /// under it is: the same one faded by `opacity` towards `backdrop` as one
    /// with the track, another as the theme states it.
    fn dimmed_over(self, rest: Option<&Self>, backdrop: Color, opacity: Option<f32>) -> Self {
        let Some(opacity) = opacity.filter(|_| rest == Some(&self)) else {
            return self;
        };
        let fill = self.look.fill();
        let look = self.look.faded_over(backdrop, opacity);
        // A see-through fill shows the track, which is faded too, through it.
        let look = match fill {
            Some(fill) => look.with_fill(Color {
                a: fill.a,
                ..faded_as_one(backdrop, backdrop, Color { a: 1.0, ..fill }, opacity)
            }),
            None => look,
        };
        Self { look, ..self }
    }

    /// Where it lies on `track`, mirrored from right to left.
    fn place(&self, track: Rectangle, rtl: bool) -> Rectangle {
        let Size { width, height } = self.size;
        Rectangle {
            x: if self.trailing == rtl {
                track.x + self.from_end
            } else {
                track.x + track.width - self.from_end - width
            },
            y: track.center_y() - height / 2.0,
            width,
            height,
        }
    }
}

/// The marks a switch shows in each of its faces, off and on.
#[derive(Debug, Default)]
pub(crate) struct Marks(Vec<((Face, bool), Vec<Mark>)>);

impl Marks {
    /// The marks of a switch on `backdrop`; none where `r` does not say that
    /// it shows them (`switch.show_state_glyphs`).
    ///
    /// # Errors
    ///
    /// As [`Look::of`], at `switch.on_mark` and `switch.off_mark`.
    pub(crate) fn of(r: &ResolvedTheme, backdrop: Color) -> Mapped<Self> {
        if r.switch.show_state_glyphs == Some(true) {
            Self::stated(r, backdrop)
        } else {
            Ok(Self::default())
        }
    }

    /// The marks `r` states, shown or not.
    ///
    /// # Errors
    ///
    /// As [`Self::of`].
    pub(crate) fn stated(r: &ResolvedTheme, backdrop: Color) -> Mapped<Self> {
        let s = &r.switch;
        let at = |state: WidgetState| -> Mapped<[Option<Mark>; 2]> {
            Ok([
                Mark::of(&s.on_mark(state), "switch.on_mark")?,
                Mark::of(&s.off_mark(state), "switch.off_mark")?,
            ])
        };
        let mut all = Vec::with_capacity(Face::ALL.len().saturating_mul(2));
        for face in Face::ALL {
            for (is_toggled, on) in [(false, WidgetState::NONE), (true, WidgetState::CHECKED)] {
                let marks = at(face.state() | on)?;
                let marks = match face {
                    Face::Disabled | Face::DisabledHovered => {
                        let rest = at(on)?;
                        (marks.into_iter().zip(&rest))
                            .filter_map(|(mark, rest)| {
                                let mark = mark?;
                                Some(mark.dimmed_over(rest.as_ref(), backdrop, s.disabled_opacity))
                            })
                            .collect()
                    }
                    _ => marks.into_iter().flatten().collect(),
                };
                all.push(((face, is_toggled), marks));
            }
        }
        Ok(Self(all))
    }

    /// The marks of a switch in `look`.
    fn shown(&self, look: (Face, bool)) -> &[Mark] {
        (self.0.iter())
            .find(|(own, _)| *own == look)
            .map_or(&[], |(_, marks)| marks.as_slice())
    }

    /// The marks of a switch in `look`, on its `track`.
    pub(crate) fn paint<Renderer: iced_core::Renderer>(
        &self,
        renderer: &mut Renderer,
        (track, rtl): (Rectangle, bool),
        look: (Face, bool),
    ) {
        for mark in self.shown(look) {
            paint_part_at(renderer, mark.place(track, rtl), &mark.look);
        }
    }
}

#[cfg(test)]
mod tests {
    use native_theme::{
        Color as ModelColor, Corners, Edges, Paint, PartPatch, Preset, Stroke, SwitchRule,
        Theme as Model, ThemeContext, ThemePatch,
    };

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    const BACKDROP: Color = Color::WHITE;

    /// material-3, which states no mark, with a mark for on `size` and `left`
    /// from the track's start, in the state `on` alone, and GNOME's ring for
    /// off, 10 by 10 of a line of 2, 8 from the track's end.
    fn marked(size: [f32; 2], left: f32, on: WidgetState) -> ResolvedTheme {
        let red = ModelColor::rgb(1.0, 0.0, 0.0);
        let bar = PartPatch::new()
            .min_size(size.map(Some))
            .margin(Edges::new(0.0, 0.0, 0.0, left));
        let ring = PartPatch::new()
            .min_size([Some(10.0); 2])
            .margin(Edges::new(0.0, 8.0, 0.0, 0.0))
            .corners(Corners::uniform(5.0))
            .stroke(Stroke::uniform(2.0, red));
        let filled = PartPatch::new().fill(Paint::solid(red));
        let patch = ThemePatch::new()
            .switch(SwitchRule::new().on_mark(bar).off_mark(ring))
            .switch(SwitchRule::new().states(on).on_mark(filled));
        let mut r = Model::preset(Preset::Material3)
            .with_patch(patch)
            .resolve(&ThemeContext::light());
        r.switch.show_state_glyphs = Some(true);
        r
    }

    /// The marks of GNOME, macOS 15 and macOS 26 on a track of 46 by 26 lie
    /// where the theme places them, from right to left mirrored. Without the
    /// marks read there was nothing on the track.
    #[test]
    fn a_mark_lies_where_the_theme_places_it() -> TestResult {
        let track = Rectangle {
            x: 100.0,
            y: 50.0,
            width: 46.0,
            height: 26.0,
        };
        let cases = [
            ([2.0, 12.0], 12.0, [12.0, 7.0], 32.0),
            ([1.0, 6.0], 10.0, [10.0, 10.0], 35.0),
            ([2.0, 8.0], 11.0, [11.0, 9.0], 33.0),
        ];
        for (size, left, [x, y], mirrored) in cases {
            let marks = Marks::of(&marked(size, left, WidgetState::NONE), BACKDROP)?;
            let places = |rtl: bool| -> Vec<[f32; 4]> {
                (marks.shown((Face::Rest, true)).iter())
                    .map(|mark| {
                        let at = mark.place(track, rtl);
                        [at.x - track.x, at.y - track.y, at.width, at.height]
                    })
                    .collect()
            };
            let [width, height] = size;
            assert_eq!(
                places(false),
                [[x, y, width, height], [28.0, 8.0, 10.0, 10.0]]
            );
            assert_eq!(
                places(true),
                [[mirrored, y, width, height], [8.0, 8.0, 10.0, 10.0]]
            );
        }
        Ok(())
    }

    /// A state with neither a fill nor a line for a mark shows none of it,
    /// macOS' off switch no bar; and where the theme does not say that the
    /// switch shows its marks, no state does.
    #[test]
    fn a_state_shows_the_marks_it_paints() -> TestResult {
        let mut r = marked([1.0, 6.0], 10.0, WidgetState::CHECKED);
        let marks = Marks::of(&r, BACKDROP)?;
        for face in Face::ALL {
            assert_eq!(marks.shown((face, false)).len(), 1, "{face:?}, off");
            assert_eq!(marks.shown((face, true)).len(), 2, "{face:?}, on");
        }
        for unsaid in [Some(false), None] {
            r.switch.show_state_glyphs = unsaid;
            let marks = Marks::of(&r, BACKDROP)?;
            assert!(marks.shown((Face::Rest, true)).is_empty());
        }
        Ok(())
    }

    /// A disabled switch's marks fade with its track, towards the window by
    /// `switch.disabled_opacity`. Without the fade the red stayed whole on
    /// the faded track.
    #[test]
    fn the_marks_fade_with_a_disabled_switch() -> TestResult {
        let mut r = marked([2.0, 12.0], 12.0, WidgetState::NONE);
        r.switch.disabled_opacity = Some(0.5);
        let marks = Marks::of(&r, BACKDROP)?;
        let [bar, ring] = marks.shown((Face::Disabled, true)) else {
            return Err("not both marks".into());
        };
        let half = Color::from_rgb(1.0, 0.5, 0.5);
        assert_eq!(bar.look.fill(), Some(half));
        assert_eq!(ring.look.border().color, half);
        Ok(())
    }
}
