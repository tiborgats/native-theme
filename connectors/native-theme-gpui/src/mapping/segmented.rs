//! The segmented control's look (0.8.3 spec, the gpui part, G13): what the
//! connector's `widgets::SegmentedControl` reads beside each segment's part,
//! and gpui-component's own values where the theme states none. Here and
//! not in `widgets`, so an application without that feature (the showcase
//! built without it) reads the same look.

use gpui::{Hsla, Pixels, Rems, rems};
use native_theme::{PartStated, ResolvedTheme, TextStyle, WidgetState};

use crate::Mapped;

/// A segment's side padding where `segmented_control.segment(NONE)` states
/// none: gpui-component's own for a segment at the default Size, 0.75 rem
/// at the theme's font size (gpui-component 1.0.0 tab/tab.rs,
/// `TabVariant::inner_paddings`), which its segmented `TabBar` gives it.
pub const SEGMENT_PADDING: Rems = rems(0.75);

/// The track's padding left and right of its segments where
/// `segmented_control.track(NONE)` states none: gpui-component's segmented
/// `TabBar`'s at the default Size, 0.25 rem at the theme's font size, none
/// above and below (gpui-component 1.0.0 tab/tab_bar.rs, `TabBar::render`).
pub const SEGMENTED_TRACK_PADDING: Rems = rems(0.25);

/// A segment's height where `segmented_control.segment(NONE)` states no
/// `min_size[1]`: gpui-component's own for a segmented tab at the default
/// Size, 2 rem at the theme's font size (tab/tab.rs, `TabVariant::height`).
pub const SEGMENT_HEIGHT: Rems = rems(2.);

/// A segment's label size where `segmented_control.label(NONE)` gives no
/// font gpui can letter it in: gpui-component's `text_sm`, which a Tab at the
/// default Size sets on itself (tab/tab.rs, `RenderOnce for Tab`; gpui
/// styled.rs, `text_sm`).
pub const SEGMENT_LABEL_SIZE: Rems = rems(0.875);

/// What the connector's `widgets::SegmentedControl` reads under an
/// installed 0.8.0 theme beside each segment's part, each value read at its
/// home, `None` where the theme states none; the control then takes
/// gpui-component's segmented `TabBar`'s own for that property alone (0.8.0
/// spec §10, rule 0), as each field says. The segments' fills, lines,
/// corners, shadows and motion are drawn from `segmented_control.segment`
/// at each state and position.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct SegmentedLook {
    /// `segmented_control.track(NONE).fill`; none drawn where unstated
    /// (0.8.3 spec, the gpui part, G13: a track only where one is stated).
    pub track: Option<Hsla>,
    /// `segmented_control.track(NONE)`'s stroke, its colour and width, where
    /// the theme states both; else no frame, as gpui-component's segmented
    /// `TabBar` draws none (tab/tab_bar.rs, `TabBar::render`).
    pub frame: Option<(Hsla, f32)>,
    /// `segmented_control.track(NONE).corners`; else gpui-component's
    /// `radius_lg` (tab/tab.rs, `TabVariant::tab_bar_radius`).
    pub radius: Option<f32>,
    /// `segmented_control.track(NONE)`'s padding round the segments, inside
    /// the frame, top, right, bottom, left ([`crate::padding_of`]); a side it
    /// leaves unstated is gpui-component's ([`Self::drawn_track_padding`]).
    pub track_padding: [Option<f32>; 4],
    /// `segmented_control.segment(NONE).corners`, every corner of every
    /// segment, where the theme states one radius for them; else `None`.
    pub segment_radius: Option<f32>,
    /// Whether the theme states `segmented_control.segment(NONE).corners` in
    /// a form that is not one radius (radii that differ corner by corner, a
    /// concentric radius).
    pub segment_corners_unmapped: bool,
    /// `segmented_control.segment(NONE).min_size[1]`; else
    /// [`SEGMENT_HEIGHT`].
    pub segment_height: Option<f32>,
    /// `segmented_control.segment(NONE)`'s padding, top, right, bottom,
    /// left ([`crate::padding_of`]); else [`SEGMENT_PADDING`] on the left
    /// and right and none above and below, as gpui-component's
    /// `inner_paddings`.
    pub padding: [Option<f32>; 4],
    /// `segmented_control.segment(SELECTED).fill`.
    pub selected: Option<Hsla>,
    /// `segmented_control.segment(HOVER).fill` where a rule states it for
    /// `HOVER`.
    pub hover: Option<Hsla>,
    /// `segmented_control.label(NONE)`, the labels' font.
    pub font: TextStyle,
    /// `segmented_control.label(NONE).color`; else gpui-component's
    /// `tab_foreground` (tab/tab.rs, `TabVariant::normal`).
    pub text: Option<Hsla>,
    /// `segmented_control.label(SELECTED).color`; else gpui-component's
    /// `tab_active_foreground` (tab/tab.rs, `TabVariant::selected`).
    pub selected_text: Option<Hsla>,
    /// `segmented_control.label(HOVER).color` where a rule states it for
    /// `HOVER`, an unselected segment's label under the pointer; else
    /// gpui-component's `tab_active_foreground` (tab/tab.rs,
    /// `TabVariant::hovered`).
    pub hover_text: Option<Hsla>,
    /// `segmented_control.separator(NONE).fill` as [`crate::fill_of`] reads
    /// it, the line before each segment after the first; where it is
    /// unstated or `Unmapped` (0.8.0 spec §10, rule 4), no line, as
    /// gpui-component's segmented `TabBar` draws none between its segments.
    pub separator: Mapped<Option<Hsla>>,
    /// `segmented_control.separator_width`, the line's width where a line
    /// is drawn.
    pub separator_width: f32,
    /// `segmented_control.segment_gap`: the room between neighbours, a
    /// negative one their overlap (KDE's -1, kde-more.md K19, K25); `None`
    /// where unstated, and neighbours adjoin.
    pub gap: Option<f32>,
}

impl SegmentedLook {
    /// The segmented control's look under `r`.
    #[must_use]
    pub fn of(r: &ResolvedTheme) -> Self {
        let s = &r.segmented_control;
        let track = s.track(WidgetState::NONE);
        let segment = s.segment(WidgetState::NONE);
        let segment_radius = crate::radius_of(&segment);
        Self {
            track: crate::fill_of(&track, "segmented_control.track(NONE).fill")
                .ok()
                .flatten(),
            frame: crate::stroke_color_of(&track).zip(crate::stroke_width_of(&track)),
            radius: crate::radius_of(&track),
            track_padding: crate::padding_of(&track),
            segment_radius,
            segment_corners_unmapped: segment_radius.is_none()
                && segment.stated.contains(PartStated::CORNERS),
            segment_height: segment.min_size[1],
            padding: crate::padding_of(&segment),
            selected: crate::fill_of(
                &s.segment(WidgetState::SELECTED),
                "segmented_control.segment(SELECTED).fill",
            )
            .ok()
            .flatten(),
            hover: crate::state_fill_of(
                &s.segment(WidgetState::HOVER),
                "segmented_control.segment(HOVER).fill",
            )
            .ok()
            .flatten(),
            font: s.label(WidgetState::NONE),
            text: crate::text_color_of(&s.label(WidgetState::NONE)),
            selected_text: crate::text_color_of(&s.label(WidgetState::SELECTED)),
            hover_text: crate::state_text_color_of(&s.label(WidgetState::HOVER)),
            separator: crate::fill_of(
                &s.separator(WidgetState::NONE),
                "segmented_control.separator(NONE).fill",
            ),
            separator_width: s.separator_width,
            gap: s.segment_gap,
        }
    }

    /// The frame's line width; none where no frame is drawn.
    #[must_use]
    pub fn frame_width(&self) -> Option<f32> {
        self.frame.map(|(_, width)| width.max(0.0))
    }

    /// The track's padding round the segments as drawn at the rem `rem`,
    /// top, right, bottom, left: each side [`Self::track_padding`] states,
    /// an unstated left or right [`SEGMENTED_TRACK_PADDING`] and an unstated
    /// top or bottom none, as gpui-component's segmented `TabBar` pads its
    /// tabs.
    #[must_use]
    pub fn drawn_track_padding(&self, rem: Pixels) -> [f32; 4] {
        let [top, right, bottom, left] = self.track_padding;
        let unstated = f32::from(SEGMENTED_TRACK_PADDING.to_pixels(rem));
        [
            top.unwrap_or_default(),
            right.unwrap_or(unstated),
            bottom.unwrap_or_default(),
            left.unwrap_or(unstated),
        ]
    }

    /// The corners of the segment at `ix` of `count`, top left, top right,
    /// bottom right, bottom left, on a track of corner `radius` at the rem
    /// `rem`, where the theme states none at the segment's position: every
    /// corner [`Self::segment_radius`] where the theme states one radius;
    /// else, where an end segment meets the frame, concentric with it --
    /// `radius` less the frame's width and the larger of the track's two
    /// paddings that meet there ([`Self::drawn_track_padding`]), never below
    /// zero -- and square elsewhere, so a segment's fill stays inside the
    /// rounded track.
    #[must_use]
    pub fn segment_corners(&self, radius: f32, ix: usize, count: usize, rem: Pixels) -> [f32; 4] {
        if let Some(stated) = self.segment_radius {
            return [stated.max(0.0); 4];
        }
        let [top, right, bottom, left] = self.drawn_track_padding(rem);
        let line = self.frame_width().unwrap_or_default();
        let inner = |a: f32, b: f32| (radius - line - a.max(b)).max(0.0);
        let square = f32::default();
        let first = ix == 0;
        let last = ix.saturating_add(1) >= count;
        [
            if first { inner(top, left) } else { square },
            if last { inner(top, right) } else { square },
            if last { inner(bottom, right) } else { square },
            if first { inner(bottom, left) } else { square },
        ]
    }

    /// The line between segments, its colour and width; none where the
    /// theme states no `separator(NONE).fill` gpui can paint.
    #[must_use]
    pub fn separator_line(&self) -> Option<(Hsla, f32)> {
        self.separator
            .ok()
            .flatten()
            .map(|colour| (colour, self.separator_width.max(0.0)))
    }
}
