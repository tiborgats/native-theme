//! [`ProgressBar`]: a progress bar in the theme's look: the groove, the
//! filled part and the value's text as `progress_bar.*` states them.

use iced_core::layout::{self, Layout};
use iced_core::renderer;
use iced_core::text;
use iced_core::time::{Duration, Instant};
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{
    Clipboard, Element, Event, Length, Point, Rectangle, Shell, Size, Theme, Widget, mouse, window,
};
use native_theme::{
    Direction, MotionPreference, PartStated, PartStyle, ResolvedTheme, WidgetState,
};

use super::row::{label_color, line_opacity, part_opacity};
use super::scroll::asked;
use super::text_line::TextLine;
use super::{state_mut, state_of};
use crate::fade::{Fade, Motion};
use crate::paint::{Look, paint_part, rounded_or};
use crate::{Mapped, Unmapped, padding_of, to_color};

mod moving;

use moving::Moving;

/// The text Breeze measures the room of the value's text by
/// (`progress_bar.label`): the box is as wide as the wider of the two.
const WHOLE: &str = "100%";

/// What a [`ProgressBar`] draws, read once from the theme
/// ([`progress_bar_look`]).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ProgressBarLook {
    /// The groove.
    pub(crate) track: Look,
    /// The filled part of a known value.
    pub(crate) fill: Look,
    /// The whole bar while the value is unknown, or the pieces that move in
    /// it.
    pub(crate) busy: Look,
    /// How the busy bar's fill moves, where the theme states it.
    moving: Option<Moving>,
    /// The busy bar's stripes, where the theme states them in two colours.
    pub(crate) stripes: Option<Stripes>,
    /// The value's text, with no content.
    pub(crate) label: TextLine<'static>,
    /// From the groove to the text's box and from the box to the bar's own
    /// edge; none where unstated, as iced's own `row` sets its children.
    label_room: [f32; 2],
    /// How the filled part goes to a new value; `None` at once.
    motion: Option<Motion>,
    /// The filled part's least length, `progress_bar.fill.min_size[0]`, also
    /// at the value 0; none where unstated.
    fill_least: f32,
    /// The bar's least width, where stated.
    min_width: Option<f32>,
    height: f32,
    /// The groove's padding, round the filled part: top, right, bottom, left.
    padding: [f32; 4],
    /// The bar fills from right to left.
    rtl: bool,
    /// `progress_bar.label_layout` `QProgressBar`: the text's box as wide
    /// as the wider of it and "100%" on whole pixels, as high as "100%",
    /// the groove on a whole pixel in it (K237).
    qt_label: bool,
    /// `progress_bar.label_layout` `GtkProgressBar`: the text above the
    /// groove, which is as long as the bar.
    label_above: bool,
    /// `progress_bar.short_fill` `BreezeCut` (K924): a filled part shorter
    /// than it is high is drawn that high long and cut at the value.
    short_cut: bool,
}

/// The [`ProgressBarLook`] of a theme `r`'s bar, `enabled` or not. Corners
/// `progress_bar.fill` leaves unstated are the groove's, iced's own bar's
/// where the theme states none for it either, as
/// [`crate::styles::progress_bar`] rounds both.
///
/// # Errors
///
/// [`crate::Unmapped`] where the theme states a value the painter cannot
/// draw.
pub(crate) fn progress_bar_look(r: &ResolvedTheme, enabled: bool) -> Mapped<ProgressBarLook> {
    let bar = &r.progress_bar;
    let state = asked(enabled);
    let track = bar.track(state);
    let fill = bar.fill(state);
    let label = bar.label(state);
    let [min_width, height] = track.min_size;
    let stated = |length: Option<f32>| length.filter(|length| length.is_finite());
    let groove = "progress_bar.track";
    let radius = iced_widget::progress_bar::primary(&Theme::Light)
        .border
        .radius
        .top_left;
    let track_look = Look::of(&rounded_or(track.clone(), radius), groove, None)?;
    // The filled part is dimmed over the window, not over the groove it lies
    // on, which would show through it.
    let window = r.colors.window.background.map(to_color);
    let dimmed = |look: Look, dim: f32| match window {
        Some(window) => look.faded_over(window, dim),
        None => look.at_opacity(dim),
    };
    let own = |flags: WidgetState| -> Mapped<Look> {
        let part = bar.fill(state | flags);
        let look = Look::of(&part, "progress_bar.fill", None)?;
        Ok(if part.stated.contains(PartStated::CORNERS) {
            look
        } else {
            look.with_radii(track_look.radii())
        })
    };
    let filled = |flags: WidgetState| -> Mapped<Look> {
        let home = "progress_bar.fill";
        let dim = part_opacity(r, state, flags, |state| bar.fill(state), home)?;
        Ok(dimmed(own(flags)?, dim))
    };
    let track_dim = part_opacity(
        r,
        state,
        WidgetState::NONE,
        |state| bar.track(state),
        groove,
    )?;
    let text = label_color(r, state, |state| bar.label(state));
    let busy = filled(WidgetState::INDETERMINATE)?;
    let stripes = match &bar.indeterminate_stripes {
        Some(stripes) => {
            if !(stripes.width.is_finite() && stripes.width > 0.0) {
                return Err(Unmapped("progress_bar.indeterminate_stripes"));
            }
            let color = |state: WidgetState| {
                let off = state.contains(WidgetState::DISABLED);
                to_color((stripes.disabled_color.filter(|_| off)).unwrap_or(stripes.color))
            };
            let dim = line_opacity(r, state, |state| Ok(Some(color(state))))?;
            let second = own(WidgetState::INDETERMINATE)?.with_fill(color(state));
            let second = dimmed(second, dim);
            let moves = bar.indeterminate_ignores_motion == Some(true)
                || r.context.motion == MotionPreference::Full;
            let period = bar
                .indeterminate_period_ms
                .filter(|ms| *ms > 0 && moves)
                .map(|ms| Duration::from_millis(u64::from(ms)));
            (second.fill() != busy.fill()).then_some(Stripes {
                width: stripes.width,
                second,
                period,
                reversed: bar.indeterminate_reversed == Some(true),
            })
        }
        None => None,
    };
    Ok(ProgressBarLook {
        motion: Motion::of_part(
            r,
            &fill,
            (
                "progress_bar.fill(NONE).transition",
                "progress_bar.fill(NONE).fades",
            ),
        ),
        fill: filled(WidgetState::NONE)?,
        busy,
        moving: Moving::of(r, state, radius)?,
        stripes,
        label: TextLine::new(r, &r.typography.over_body(Some(&label)), "").color_maybe(text),
        label_room: [bar.label_gap.or(r.layout.widget_gap), bar.label_end_inset]
            .map(|length| stated(length).unwrap_or_default()),
        fill_least: least_length(&fill),
        min_width,
        height: height.unwrap_or(iced_widget::ProgressBar::<Theme>::DEFAULT_GIRTH),
        padding: padding_of(&track).map(Option::unwrap_or_default),
        rtl: r.context.direction == Direction::Rtl,
        track: track_look.at_opacity(track_dim),
        qt_label: matches!(
            bar.label_layout,
            Some(native_theme::ProgressLabelLayout::QProgressBar)
        ),
        label_above: matches!(
            bar.label_layout,
            Some(native_theme::ProgressLabelLayout::GtkProgressBar)
        ),
        short_cut: matches!(
            bar.short_fill,
            Some(native_theme::ProgressShortFill::BreezeCut)
        ),
    })
}

/// The least length of a filled part `fill`, its `min_size[0]`; 0, no least
/// one, where it states none.
fn least_length(fill: &PartStyle) -> f32 {
    let [least, _] = fill.min_size;
    least
        .filter(|least| least.is_finite() && *least > 0.0)
        .unwrap_or_default()
}

/// A progress bar of the theme's look, `progress_bar.track`'s least height
/// high, iced's own where unstated, the part of it `value` gives filled from
/// the side reading starts at, never shorter than `progress_bar.fill`'s least
/// width where the theme states one (macos-tahoe's, also at 0). A new value is shown at once, or moved to
/// where the filled part states a `transition` and no `fades`. Where the
/// theme states `progress_bar.short_fill` `BreezeCut` (kde-breeze, K924), a
/// part shorter than it is high is the end of one as long as it is high,
/// cut at the value, its start rounded by the fill's corners and its far
/// end straight; else, as iced's own bar, it is one part of its own length
/// in the fill's corners.
/// [`Self::label`] shows the value's text beside it.
///
/// A bar whose value is unknown (`None`) is filled whole, in the look of
/// `WidgetState::INDETERMINATE`. Where the theme states
/// `progress_bar.indeterminate_motion`, pieces of that look move in it, each
/// as long and where `ProgressBarWidget::indeterminate_spans` has it, one at
/// an end of the bar never shorter than that state's fill's least width, so
/// that a fill that rests at the ends (`progress_bar.indeterminate_rest_ms`)
/// is seen there, from the side reading starts at, in the groove `progress_bar.track` states for
/// `INDETERMINATE`; under `IndeterminateMotion::Segments` the groove is drawn
/// only where that has a fill. Without it, where the theme states
/// `progress_bar.indeterminate_stripes`, as Breeze draws it (K56): bands of
/// the stripes' width, in turn in that look and in the stripes' colour
/// (their `disabled_color` in a disabled bar, where stated), moving one
/// pair in `progress_bar.indeterminate_period_ms` in reading direction, or
/// against it where the theme states `progress_bar.indeterminate_reversed`
/// (kde-breeze's at a busy step duration whose move a frame is past half a
/// pair: K532), a whole physical pixel at a time; where both colours are the
/// same (Breeze's disabled bar, K223) the bar is that fill alone. Pieces and
/// stripes stand still, the pieces as a bar filled whole, where the period
/// is unstated or 0, where a piece's curve draws none
/// ([`crate::widgets::transitions_unmapped`]), while the bar is out of view,
/// and under reduced or no motion unless the theme states they move whatever
/// the motion is (`progress_bar.indeterminate_ignores_motion`, kde-breeze's:
/// K56, K110).
///
/// ```rust,no_run
/// use native_theme_iced::native_theme::ResolvedTheme;
/// use native_theme_iced::widgets::ProgressBar;
///
/// # fn f(resolved: &ResolvedTheme, loaded: f32) -> native_theme_iced::Mapped<iced::Element<'static, ()>> {
/// // `loaded` a share of 1.
/// Ok(ProgressBar::new(resolved, Some(loaded))?
///     .label(format!("{:.0}%", loaded * 100.0))
///     .width(200.0)
///     .into())
/// # }
/// ```
#[derive(Clone, Debug)]
pub struct ProgressBar {
    look: Box<ProgressBarLook>,
    /// [`Self::look`] disabled.
    disabled: Box<ProgressBarLook>,
    enabled: bool,
    /// The share filled, from 0 to 1; `None` while unknown.
    value: Option<f32>,
    /// The value's text, where the application shows one.
    label: Option<String>,
    width: Length,
}

impl ProgressBar {
    /// A progress bar of `r` at `value`, a share of the whole held to 0 to 1
    /// (none of it filled for one that is not a number), or `None` while the
    /// end is unknown; as wide as it can be.
    ///
    /// # Errors
    ///
    /// [`crate::Unmapped`] where the theme states a value the bar cannot
    /// draw.
    pub fn new(r: &ResolvedTheme, value: Option<f32>) -> Mapped<Self> {
        Ok(Self {
            look: Box::new(progress_bar_look(r, true)?),
            disabled: Box::new(progress_bar_look(r, false)?),
            enabled: true,
            value: value.map(|value| {
                if value.is_nan() {
                    0.0
                } else {
                    value.clamp(0.0, 1.0)
                }
            }),
            label: None,
            width: Length::Fill,
        })
    }

    /// The value's text, "40%" (KDE's bars show it), in
    /// `progress_bar.label`: at the bar's end, at its start under a theme
    /// read from right to left, the groove `progress_bar.label_gap` from
    /// the text's box (`layout.widget_gap` where unstated, none where that
    /// is too) and the box `progress_bar.label_end_inset` from the bar's
    /// edge (none where unstated). Where the theme states
    /// `progress_bar.label_layout` `QProgressBar` (K237), the box is as wide
    /// as the wider of the text and "100%", on whole pixels, the text
    /// centred in it, and an empty text keeps its room; else the box is the
    /// text's own. The bar is then as high as the text where
    /// that is higher than the groove, which lies in the middle. Where it
    /// states `GtkProgressBar` the text stands above the groove instead,
    /// from the side reading starts at, `progress_bar.label_gap` between the
    /// two and the groove as long as the bar. A bar
    /// whose value is unknown shows none and keeps none. The text is lettered
    /// in `typography.body` where the theme states no letters for
    /// `progress_bar.label`; its font is the theme's with the `system-fonts`
    /// feature, the renderer's own without it.
    #[must_use]
    pub fn label(self, label: impl Into<String>) -> Self {
        Self {
            label: Some(label.into()),
            ..self
        }
    }

    /// Whether the bar is drawn enabled; a disabled one asks its groove, its
    /// filled part and its text with `DISABLED`.
    #[must_use]
    pub fn enabled(self, enabled: bool) -> Self {
        Self { enabled, ..self }
    }

    /// The bar's width.
    #[must_use]
    pub fn width(self, width: impl Into<Length>) -> Self {
        Self {
            width: width.into(),
            ..self
        }
    }

    /// The look drawn.
    fn look(&self) -> &ProgressBarLook {
        if self.enabled {
            &self.look
        } else {
            &self.disabled
        }
    }

    /// The text drawn: none while the value is unknown.
    fn line(&self) -> Option<TextLine<'_>> {
        self.value?;
        let label = self.label.as_deref()?;
        Some(self.look().label.with_content(label))
    }

    /// The box `line`, the text drawn, is centred in: its width, and the
    /// height of the text that sizes it. Under `QProgressBar` Qt's box, as
    /// wide as the wider of the text and [`WHOLE`] on whole pixels, as Qt's
    /// font metrics give it (K237); else the text's own.
    fn label_box<Renderer: text::Renderer<Font = iced_core::Font>>(
        &self,
        line: &TextLine<'_>,
        renderer: &Renderer,
    ) -> Size {
        let qt = self.look().qt_label;
        let own = self
            .label
            .as_deref()
            .map_or(Size::ZERO, |own| line.size_of(own, renderer));
        let whole = if qt {
            line.size_of(WHOLE, renderer)
        } else {
            own
        };
        let room = whole.width.max(own.width);
        Size::new(if qt { room.ceil() } else { room }, whole.height)
    }
}

/// A busy bar's stripes as Breeze draws them (K56): bands `width` wide in
/// turn in the busy look and in `second`, one pair passing in `period`.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Stripes {
    /// One band's width, in logical pixels.
    width: f32,
    /// Every second band: the busy look in the stripes' colour.
    second: Look,
    /// The time one pair takes to pass; `None` where they stand still.
    period: Option<Duration>,
    /// They move against the reading direction
    /// (`progress_bar.indeterminate_reversed`).
    reversed: bool,
}

/// What a bar keeps between frames.
#[derive(Default)]
struct State {
    /// A known value, on its way where the theme moves it, and the time of
    /// the last frame.
    known: Option<(Fade<f32>, Instant)>,
    /// While a busy bar moves: when it set off, and the time of the last
    /// frame.
    busy: Option<(Instant, Instant)>,
    /// The label's box's width at the last layout ([`ProgressBar::label_box`]).
    label_width: Option<f32>,
}

/// One pair of bands `width` wide at `scale`, in whole physical pixels, at
/// least 2.
fn pair_of(width: f32, scale: f32) -> u32 {
    ((width + width) * scale).round().max(2.0) as u32
}

/// How many physical pixels stripes whose pair of `pair` pixels passes in
/// `period` have moved `elapsed` after they set off: `elapsed · pair /
/// period`, down to a whole one.
fn steps_in(elapsed: Duration, period: Duration, pair: u32) -> u128 {
    elapsed
        .as_nanos()
        .saturating_mul(u128::from(pair))
        .checked_div(period.as_nanos().max(1))
        .unwrap_or_default()
}

/// When stripes that set off at `start` move their `steps + 1`-th pixel:
/// `(steps + 1) · period / pair` after it, up to a whole nanosecond.
fn step_at(start: Instant, steps: u128, period: Duration, pair: u32) -> Option<Instant> {
    let after = steps
        .saturating_add(1)
        .saturating_mul(period.as_nanos())
        .div_ceil(u128::from(pair.max(1)));
    start.checked_add(Duration::from_nanos(u64::try_from(after).ok()?))
}

/// `stripes` over `room` in turn in `first` and in the stripes' second
/// look, moved `offset` physical pixels in reading direction (towards the
/// left where `rtl`): the band edges at `offset + i · pair / 2` from the
/// side reading starts at, on whole physical pixels. A band clear of the
/// rounded ends, where neither look draws a line, is a square quad of its
/// own; any other is the whole room's part clipped to the band, so that the
/// ends keep the room's corners and line. No two bands overlap, so a
/// translucent colour is laid once.
fn paint_stripes<Renderer: iced_core::Renderer>(
    renderer: &mut Renderer,
    room: Rectangle,
    (first, stripes): (&Look, &Stripes),
    (offset, rtl): (u32, bool),
    viewport: &Rectangle,
) {
    let scale = crate::scale::current();
    let start = (room.x * scale).round();
    let end = ((room.x + room.width) * scale).round();
    let long = end - start;
    if !(long.is_finite() && long > 0.0) {
        paint_part(renderer, room, first);
        return;
    }
    // The whole physical pixels the room touches: a band's clip, which iced
    // rounds to whole pixels, must not cut off the room's partly covered
    // edge rows, nor the end bands its partly covered end columns.
    let placed = crate::scale::on_pixels(room);
    let hull = [
        (placed.x * scale).floor(),
        (placed.y * scale).floor(),
        ((placed.x + placed.width) * scale).ceil(),
        ((placed.y + placed.height) * scale).ceil(),
    ];
    let pair = pair_of(stripes.width, scale) as f32;
    let radius = first.radii().into_iter().fold(0.0, f32::max) * scale;
    let square = !(first.draws_line() || stripes.second.draws_line());
    let offset = offset as f32;
    let edge = |i: i64| (offset + i as f32 * pair / 2.0).round();
    let mut i: i64 = -2;
    while edge(i) < long {
        let (from, to) = (edge(i).max(0.0), edge(i.saturating_add(1)).min(long));
        if to > from {
            let look = if i.rem_euclid(2) == 0 {
                first
            } else {
                &stripes.second
            };
            let (left, right) = if rtl {
                (end - to, end - from)
            } else {
                (start + from, start + to)
            };
            let band = Rectangle {
                x: left / scale,
                width: (right - left) / scale,
                ..room
            };
            let [hull_left, hull_top, hull_right, hull_bottom] = hull;
            let clip_left = if left <= start { hull_left } else { left };
            let clip_right = if right >= end { hull_right } else { right };
            let clip = Rectangle {
                x: clip_left / scale,
                y: hull_top / scale,
                width: (clip_right - clip_left) / scale,
                height: (hull_bottom - hull_top) / scale,
            };
            if square && from >= radius && to <= long - radius {
                paint_part(renderer, band, &look.clone().with_radii([0.0; 4]));
            } else if let Some(clip) = clip.intersection(viewport).filter(|_| look.draws()) {
                renderer.with_layer(clip, |renderer| paint_part(renderer, room, look));
            }
        }
        i = i.saturating_add(1);
    }
}

/// The groove, then the text where the bar shows one.
impl<Message, Renderer> Widget<Message, Theme, Renderer> for ProgressBar
where
    Renderer: text::Renderer<Font = iced_core::Font>,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn children(&self) -> Vec<Tree> {
        self.line()
            .iter()
            .map(|line| Tree::new(line as &dyn Widget<Message, Theme, Renderer>))
            .collect()
    }

    fn diff(&self, tree: &mut Tree) {
        let line = self.line();
        let lines: Vec<&dyn Widget<Message, Theme, Renderer>> =
            line.iter().map(|line| line as _).collect();
        tree.diff_children(&lines);
    }

    fn size(&self) -> Size<Length> {
        Size::new(self.width, Length::Shrink)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let look = self.look();
        let limits = match look.min_width {
            Some(width) => limits.min_width(width),
            None => *limits,
        };
        let label_box = self.line().map(|line| self.label_box(&line, renderer));
        if let Some(state) = state_mut::<State>(tree) {
            state.label_width = label_box.map(|label_box| label_box.width);
        }
        let line = self.line().zip(label_box).zip(tree.children.first_mut());
        let Some(((mut line, label_box), tree)) = line else {
            let size = limits.resolve(self.width, look.height, Size::new(0.0, look.height));
            let groove = layout::Node::new(size);
            return layout::Node::with_children(size, vec![groove]);
        };
        let [gap, inset] = look.label_room;
        if look.label_above {
            let height = label_box.height + gap + look.height;
            let size = limits.resolve(self.width, height, Size::new(0.0, height));
            let text = Widget::<Message, Theme, Renderer>::layout(
                &mut line,
                tree,
                renderer,
                &layout::Limits::new(Size::ZERO, Size::new(size.width, label_box.height)),
            );
            let start = if look.rtl {
                size.width - text.size().width
            } else {
                0.0
            };
            let groove = layout::Node::new(Size::new(size.width, look.height))
                .move_to(Point::new(0.0, size.height - look.height));
            return layout::Node::with_children(
                size,
                vec![groove, text.move_to(Point::new(start, 0.0))],
            );
        }
        let room = label_box.width;
        let height = look.height.max(label_box.height);
        let size = limits.resolve(self.width, height, Size::new(0.0, height));
        let width = (size.width - room - gap - inset).max(0.0);
        let text = Widget::<Message, Theme, Renderer>::layout(
            &mut line,
            tree,
            renderer,
            &layout::Limits::new(Size::ZERO, Size::new(room, size.height)),
        );
        let start = if look.rtl {
            inset
        } else {
            size.width - inset - room
        };
        let at = Point::new(
            start + (room - text.size().width) / 2.0,
            (size.height - text.size().height) / 2.0,
        );
        let down = (size.height - look.height) / 2.0;
        let groove = layout::Node::new(Size::new(width, look.height)).move_to(Point::new(
            if look.rtl { size.width - width } else { 0.0 },
            if look.qt_label { down.floor() } else { down },
        ));
        layout::Node::with_children(size, vec![groove, text.move_to(at)])
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        if let Some(((mut line, tree), layout)) = self
            .line()
            .zip(tree.children.first_mut())
            .zip(layout.children().nth(1))
        {
            Widget::<Message, Theme, Renderer>::operate(
                &mut line, tree, layout, renderer, operation,
            );
        }
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _renderer: &Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let Event::Window(window::Event::RedrawRequested(now)) = event else {
            return;
        };
        let look = self.look();
        let stripes = look
            .stripes
            .as_ref()
            .and_then(|stripes| Some((stripes.width, stripes.period?)));
        let moves = match &look.moving {
            Some(moving) => moving.moves(),
            None => stripes.is_some(),
        };
        let Some(state) = state_mut::<State>(tree) else {
            return;
        };
        let Some(value) = self.value else {
            state.known = None;
            if !moves {
                state.busy = None;
                return;
            }
            let (start, last) = state.busy.get_or_insert((*now, *now));
            *last = *now;
            let shown = layout
                .children()
                .next()
                .is_some_and(|groove| groove.bounds().intersects(viewport));
            if !shown {
                return;
            }
            if let Some(moving) = &look.moving {
                moving.ask(shell, (now.saturating_duration_since(*start), *now));
            } else if let Some((width, period)) = stripes {
                let pair = pair_of(width, crate::scale::current());
                let steps = steps_in(now.saturating_duration_since(*start), period, pair);
                if let Some(next) = step_at(*start, steps, period, pair) {
                    shell.request_redraw_at(next);
                }
            }
            return;
        };
        state.busy = None;
        let (shown, last) = state
            .known
            .get_or_insert_with(|| (Fade::new(value, *now), *now));
        shown.go(value, self.look().motion, *now);
        *last = *now;
        shown.request_frames(*now, shell);
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        // What the bar paints is cut to its box below scale 1 (CHILD).
        let _widget = crate::scale::widget_drawn(layout.bounds());
        let look = self.look();
        let mut parts = layout.children();
        let Some(bounds) = parts.next().map(|groove| groove.bounds()) else {
            return;
        };
        let label_width = state_of::<State>(tree).and_then(|state| state.label_width);
        if let Some(((line, tree), layout)) =
            self.line().zip(tree.children.first()).zip(parts.next())
        {
            // Centred in its box as Qt centres a label's text, where the
            // theme states `QtFontMetrics` (K325, K350).
            let width = match label_width {
                Some(width) => width,
                None => self.label_box(&line, renderer).width,
            };
            let text = layout.bounds();
            let room = Rectangle {
                x: text.center_x() - width / 2.0,
                width,
                ..text
            };
            super::text_line::with_centring(room, || {
                Widget::<Message, Theme, Renderer>::draw(
                    &line, tree, renderer, theme, style, layout, cursor, viewport,
                );
            });
        }
        // The motion of the fill, where the value is unknown.
        let moving = look.moving.as_ref().filter(|_| self.value.is_none());
        let groove = match moving {
            Some(moving) => moving.groove.as_ref(),
            None => Some(&look.track),
        };
        if let Some(groove) = groove {
            paint_part(renderer, bounds, groove);
        }
        let [top, right, bottom, left] = look.padding;
        let room = Rectangle {
            x: bounds.x + left,
            y: bounds.y + top,
            width: bounds.width - left - right,
            height: bounds.height - top - bottom,
        };
        if !(room.width > 0.0 && room.height > 0.0) {
            return;
        }
        if let Some(moving) = moving {
            let elapsed = match state_of::<State>(tree).and_then(|state| state.busy) {
                Some((start, now)) => now.saturating_duration_since(start),
                None => Duration::ZERO,
            };
            let at = (elapsed, look.rtl);
            moving.paint(renderer, room, &look.busy, at, viewport);
            return;
        }
        let Some(value) = self.value else {
            let Some(stripes) = &look.stripes else {
                paint_part(renderer, room, &look.busy);
                return;
            };
            let offset = match (state_of::<State>(tree), stripes.period) {
                (
                    Some(State {
                        busy: Some((start, now)),
                        ..
                    }),
                    Some(period),
                ) => {
                    let pair = pair_of(stripes.width, crate::scale::current());
                    let steps = steps_in(now.saturating_duration_since(*start), period, pair);
                    let step = steps
                        .checked_rem(u128::from(pair))
                        .and_then(|step| u32::try_from(step).ok())
                        .unwrap_or_default();
                    if stripes.reversed {
                        pair.saturating_sub(step)
                            .checked_rem(pair)
                            .unwrap_or_default()
                    } else {
                        step
                    }
                }
                _ => 0,
            };
            paint_stripes(
                renderer,
                room,
                (&look.busy, stripes),
                (offset, look.rtl),
                viewport,
            );
            return;
        };
        let value = match state_of::<State>(tree) {
            Some(State {
                known: Some((shown, now)),
                ..
            }) if look.motion.is_some() => shown.look(*now).clamp(0.0, 1.0),
            _ => value,
        };
        let width = (value * room.width).max(look.fill_least.min(room.width));
        if width > 0.0 {
            let filled = |width: f32| Rectangle {
                x: if look.rtl {
                    room.x + room.width - width
                } else {
                    room.x
                },
                width,
                ..room
            };
            let least = room.height.min(room.width);
            if width >= least || !look.short_cut {
                paint_part(renderer, filled(width), &look.fill);
            } else if let Some(clip) = filled(width)
                .intersection(viewport)
                .filter(|_| look.fill.draws())
            {
                renderer.with_layer(clip, |renderer| {
                    paint_part(renderer, filled(least), &look.fill);
                });
            }
        }
    }
}

impl<'a, Message, Renderer> From<ProgressBar> for Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Renderer: text::Renderer<Font = iced_core::Font> + 'a,
{
    fn from(bar: ProgressBar) -> Self {
        Element::new(bar)
    }
}

#[cfg(test)]
mod tests;
