//! Where and how large a dialog's or a popover's panel stands on its way in or
//! out.

use std::borrow::Cow;

use iced_core::{Event, Point, Rectangle, Transformation, Vector, mouse, renderer, touch};
use native_theme::{DialogEntranceStyle, ResolvedTheme};

use crate::{Mapped, Unmapped};

/// What a dialog's panel comes in from beside its opacity, as
/// `dialog.entrance` names it: its place where `None`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Start {
    /// This far below its place.
    Below(f32),
    /// This share of its size, about its middle.
    Scale(f32),
}

impl Start {
    /// `r`'s: `dialog.entrance_distance` under `FadeRise`,
    /// `dialog.entrance_scale` under `ScaleFade`, which only fades where the
    /// theme states none.
    ///
    /// # Errors
    ///
    /// [`Unmapped`] where the scale is not finite and above 0.
    pub(super) fn of(r: &ResolvedTheme) -> Mapped<Option<Self>> {
        let d = &r.dialog;
        Ok(match d.entrance {
            Some(DialogEntranceStyle::FadeRise) => d.entrance_distance.map(Self::Below),
            Some(DialogEntranceStyle::ScaleFade) => match d.entrance_scale {
                Some(scale) if !(scale.is_finite() && scale > 0.0) => {
                    return Err(Unmapped("dialog.entrance_scale"));
                }
                scale => scale.map(Self::Scale),
            },
            _ => None,
        })
    }
}

/// How a panel, a dialog's or a popover's, is drawn in one frame: scaled, then
/// moved.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Stand {
    /// 0 where nothing of it is drawn.
    scale: f32,
    offset: Vector,
}

impl Stand {
    /// A panel come `progress` of the way from the share `start` of its size,
    /// the point `about` staying where it is: 1 at its size, above it where the
    /// curve passes its end, as a spring does.
    pub(crate) fn growing(start: f32, progress: f32, about: Point) -> Self {
        let scale = 1.0 + (start - 1.0) * (1.0 - progress);
        // A curve far past its end, on the way from a larger panel or out to a
        // small one, would turn it over.
        let scale = if scale > 0.0 { scale } else { start.min(1.0) };
        Self {
            scale,
            offset: Vector::new(about.x * (1.0 - scale), about.y * (1.0 - scale)),
        }
    }

    /// A panel at its place.
    pub(crate) const PLACE: Self = Self {
        scale: 1.0,
        offset: Vector::ZERO,
    };

    /// The panel whose place is `bounds` come `progress` of the way from
    /// `start`: 1 at its place, above it where the curve passes its end, as
    /// a spring does.
    pub(super) fn of(start: Option<Start>, progress: f32, bounds: Rectangle) -> Self {
        match start {
            Some(Start::Scale(start)) => Self::growing(start, progress, bounds.center()),
            Some(Start::Below(distance)) => Self {
                scale: 1.0,
                offset: Vector::new(0.0, (1.0 - progress.clamp(0.0, 1.0)) * distance),
            },
            None => Self::PLACE,
        }
    }

    /// How far the panel's layout stands from where it meets the pointer and
    /// its overlays open: where it is drawn while it is drawn at its own
    /// size, and its place at rest while it is scaled, as input lands there
    /// and iced gives an overlay no scale.
    pub(super) fn shift(self) -> Vector {
        if self.scale == 1.0 {
            self.offset
        } else {
            Vector::ZERO
        }
    }

    /// The point of the panel's layout that `point` of the window meets.
    fn back(self, point: Point) -> Point {
        let shift = self.shift();
        Point::new(point.x - shift.x, point.y - shift.y)
    }

    /// `cursor` as the panel's layout meets it.
    pub(super) fn cursor(self, cursor: mouse::Cursor) -> mouse::Cursor {
        match cursor {
            mouse::Cursor::Available(point) => mouse::Cursor::Available(self.back(point)),
            mouse::Cursor::Levitating(point) => mouse::Cursor::Levitating(self.back(point)),
            mouse::Cursor::Unavailable => mouse::Cursor::Unavailable,
        }
    }

    /// `event` as the panel's layout meets it: the pointer's or a finger's own
    /// place, by which a drag goes, as [`Self::cursor`]'s.
    pub(super) fn event(self, event: &Event) -> Cow<'_, Event> {
        use mouse::Event::CursorMoved;
        use touch::Event::{FingerLifted, FingerLost, FingerMoved, FingerPressed};
        let moved = match event {
            Event::Mouse(CursorMoved { position }) => Event::Mouse(CursorMoved {
                position: self.back(*position),
            }),
            Event::Touch(touch) => Event::Touch(match *touch {
                FingerPressed { id, position } => FingerPressed {
                    id,
                    position: self.back(position),
                },
                FingerMoved { id, position } => FingerMoved {
                    id,
                    position: self.back(position),
                },
                FingerLifted { id, position } => FingerLifted {
                    id,
                    position: self.back(position),
                },
                FingerLost { id, position } => FingerLost {
                    id,
                    position: self.back(position),
                },
            }),
            other => return Cow::Borrowed(other),
        };
        Cow::Owned(moved)
    }

    /// `viewport` as the panel's layout meets the input in it.
    pub(super) fn view(self, viewport: &Rectangle) -> Rectangle {
        Rectangle::new(self.back(viewport.position()), viewport.size())
    }

    /// The part of the panel's layout that is drawn in `viewport`.
    pub(crate) fn drawn_view(self, viewport: &Rectangle) -> Rectangle {
        Rectangle {
            x: (viewport.x - self.offset.x) / self.scale,
            y: (viewport.y - self.offset.y) / self.scale,
            width: viewport.width / self.scale,
            height: viewport.height / self.scale,
        }
    }

    /// What `draw` draws at the panel's layout, where the panel stands.
    pub(crate) fn draw<Renderer: renderer::Renderer>(
        self,
        renderer: &mut Renderer,
        draw: impl FnOnce(&mut Renderer),
    ) {
        if self.scale == 1.0 {
            renderer.with_translation(self.offset, draw);
        } else if self.scale > 0.0 {
            renderer.with_translation(self.offset, |renderer| {
                renderer.with_transformation(Transformation::scale(self.scale), draw);
            });
        }
    }
}
