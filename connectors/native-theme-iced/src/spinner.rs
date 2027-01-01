//! [`Spinner`]: the busy icon of the theme, its wheel of spokes, the icon
//! set's loading indicator, or an arc at the theme's stroke.

use std::cell::Cell;
use std::f32::consts::TAU;
use std::num::NonZeroU32;
use std::sync::Arc;
use std::time::Duration;

use iced_core::layout::{self, Layout};
use iced_core::renderer;
use iced_core::time::Instant;
use iced_core::widget::{Tree, Widget, tree};
use iced_core::{
    Clipboard, Color, Element, Event, Length, Point, Radians, Rectangle, Shell, Size, Theme, mouse,
    window,
};
use iced_widget::graphics::geometry;
use native_theme::icons::{
    AnimatedIcon, IconData, IconSet, TransformAnimation, load_icon_indicator,
};
use native_theme::rasterize::rasterize_svg;

use crate::fade::{Fade, Motion};
use crate::icons::{animated_frames_to_svg_handles_for, set_svg_handle, to_image_handle};
use crate::widgets::{own_colors_at, state_mut, state_of};

mod lines;
mod place;

pub(crate) use lines::{ArcLook, Wheel};
use lines::{Sweep, Turned};
pub(crate) use place::Sizes;

/// The period of the arc, the wheel and the busy icon where the theme states
/// none: a turn a second, egui's `Spinner`'s speed (egui 0.36.2
/// `src/widgets/spinner.rs:47-48`, the start angle `time * TAU`).
const PERIOD: Duration = Duration::from_secs(1);

/// A loading indicator `spinner.diameter` across, centred in a square of
/// `spinner.room` where the theme states one. `spinner.kind` says which of
/// four it is.
///
/// **The busy icon** (`SpinnerKind::Icon`): the icon of the role
/// `IconRole::StatusBusy` of the icon set, and for a freedesktop set of the
/// icon theme, given, in the theme's colours
/// ([`role_icon_to_svg_handle`](crate::icons::role_icon_to_svg_handle)),
/// turned once per `spinner.period_ms`, once a second where unstated. A set
/// without the icon gets the arc.
///
/// **The wheel** (`SpinnerKind::Spokes`): the spokes `spinner.spokes` states,
/// each a line with round ends inside its length, in `spinner.color` at its
/// own opacity, the first at the top as it starts and each next one further
/// counter-clockwise, turned clockwise once per `spinner.period_ms`, once a
/// second where unstated.
///
/// **The icon set's indicator**, where the theme states no kind. Where the
/// icon set has an animated
/// indicator — `native_theme::icons::load_icon_indicator`, for a freedesktop
/// set of the icon theme given (the system's where `None`) — that indicator
/// is drawn, recoloured `spinner.color` for the
/// monochrome bundled sets (Material, Lucide). A freedesktop indicator keeps
/// its own colours, except that its `currentColor` is filled in with
/// `colors.window.foreground` where the document sets no `color` of its own
/// (`native_theme::icons::fill_current_color`): a symbolic
/// `process-working-symbolic` (GNOME's spinner) is drawn in the text colour,
/// while Breeze's (whose stylesheet states its colour) keeps Breeze's colours.
/// It plays one frame per `frame_duration_ms`, or rotates once per
/// `spinner.period_ms`, where that is unstated once per its
/// `TransformAnimation::Spin` period, and holds on its first frame under
/// reduced motion.
///
/// **An arc otherwise** (`SpinnerKind::Arc`), and where the set has none
/// (`SfSymbols`, `SegoeFluent`,
/// or its icon feature is off), where no frame of a frame sequence is SVG (its
/// frames go through `icons::animated_frames_to_svg_handles_for`, which
/// leaves RGBA frames out), or where a turned image is neither SVG nor RGBA,
/// it draws a 240° arc on a canvas: `spinner.diameter` across its outer edge,
/// in `spinner.color` at `spinner.stroke_width`, rotating once per
/// `spinner.period_ms` where the theme states it, else once a second (the
/// widest sweep of egui's `Spinner` and its speed). Under reduced motion it
/// stands still at angle 0. Where the theme states `spinner.arc_motion` and a
/// period, the arc grows, shrinks and turns as `SpinnerWidget::arc_ends` has
/// it, and stands still where it is longest. Its ends are round where the
/// theme states the kind `Arc` or that motion. Under it lies, where the theme
/// states `spinner.ring_color`, the full ring of the same circle and stroke.
///
/// A period never changes the frame duration of an indicator made of frames.
///
/// Where the theme states `spinner.ignores_motion` `true`, each of them goes
/// on under reduced motion ([`Spinner::is_moving`]).
///
/// It **fades** in as `spinner.fade` states it from its first frame on, and
/// out where [`Spinner::running`] stops it; at once where the theme states no
/// fade, one of 0 ms, or less motion.
///
/// In a place of the application's size it is as large as the theme lets it
/// be there ([`Spinner::in_place`]).
///
/// An SVG that turns is rasterised once, at the scale
/// [`window_scale`](crate::widgets::window_scale) states, raised to a whole
/// one, and its pixels turned; where none states one, at twice the diameter,
/// sharp in a window at scale 2, a little harder-edged below it and softer
/// above.
///
/// **iced's software renderer** (tiny-skia) places a picture at a whole
/// number of its own pixels and turns it about the place asked for. The
/// spinner asks for such a place, which a scrolled page keeps where a whole
/// number of the picture's pixels make one of the window's logical ones: an
/// SVG at a `diameter` that is a whole number. Any other picture turns up to
/// one of its own pixels off its middle in a scrolled page, each way, and so
/// circles by as much.
///
/// **Build it once** per theme and icon set -- [`crate::spinner()`] reads the
/// icon theme from the file system and recolours every frame -- and call
/// [`Spinner::view`] with the time since the animation started, redrawing on
/// a timer (`iced::time::every`) while it shows.
///
/// ```rust,no_run
/// use native_theme_iced::native_theme::{MotionPreference, ResolvedTheme};
///
/// # fn f(resolved: &ResolvedTheme, start: std::time::Instant) -> native_theme_iced::Mapped<iced::Element<'static, ()>> {
/// // On a theme or icon-set change:
/// let spinner = native_theme_iced::spinner(
///     resolved,
///     resolved.icons.set,
///     resolved.icons.theme.as_deref(),
/// )?;
/// // In view(), `start` an `Instant` the application keeps:
/// let reduce_motion = resolved.context.motion != MotionPreference::Full;
/// Ok(spinner.view(start.elapsed(), reduce_motion))
/// # }
/// ```
///
/// Requires the `spinner` feature (on by default).
#[derive(Debug, Clone)]
pub struct Spinner {
    drawn: Drawn,
    diameter: f32,
    /// The side of the square it stands in.
    room: f32,
    sizes: Sizes,
    stroke_width: f32,
    color: Color,
    arc: ArcLook,
    /// The arc's and the wheel's period.
    period: Duration,
    /// How it appears and vanishes; `None` at once.
    fade: Option<Motion>,
    /// Whether it goes on under reduced motion.
    ignores_motion: bool,
    running: bool,
}

/// What a [`Spinner`] draws.
#[derive(Debug, Clone)]
enum Drawn {
    /// The indicator's frames, each `frame_ms` long.
    Frames {
        frames: Arc<[Frame]>,
        frame_ms: NonZeroU32,
    },
    /// One image turned once every `period`.
    Spin { frame: Frame, period: Duration },
    /// The wheel of spokes.
    Wheel(Wheel),
    /// Neither an icon nor an indicator: the arc.
    Arc,
}

/// The kind of spinner the theme asks for (`spinner.kind`).
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Wanted {
    /// None stated: the icon set's animated indicator.
    Indicator,
    /// `SpinnerKind::Icon`: the role icon `StatusBusy`.
    Icon,
    /// `SpinnerKind::Arc`.
    Arc,
    /// `SpinnerKind::Spokes`.
    Spokes(Wheel),
}

/// One image of an indicator, in the widget that draws it.
#[derive(Debug, Clone)]
enum Frame {
    Svg(iced_core::svg::Handle),
    Image(iced_core::image::Handle),
}

impl Frame {
    /// `data`, an icon of `set`, as a handle, its SVG coloured in `color` as
    /// `set` colours it; `None` where it is neither SVG nor RGBA.
    fn of(data: &IconData, set: IconSet, color: Option<Color>) -> Option<Self> {
        set_svg_handle(set, data, color)
            .map(Self::Svg)
            .or_else(|| to_image_handle(data).map(Self::Image))
    }
}

/// What a [`Spinner`] reads of a theme, every read in one place, so the
/// contract's colour-leaf coverage test sees the widget's reads as it sees a
/// style's.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Look {
    /// `spinner.kind`.
    pub(crate) wanted: Wanted,
    /// `spinner.diameter`: the spinner's size.
    pub(crate) diameter: f32,
    /// `spinner.room`: the side of the square it is centred in, the diameter
    /// where `None`.
    pub(crate) room: Option<f32>,
    /// `spinner.min_diameter`, `spinner.max_diameter` and
    /// `spinner.stroke_scales`: its sizes in the application's place.
    pub(crate) sizes: Sizes,
    /// `spinner.stroke_width`: the arc's stroke.
    pub(crate) stroke_width: f32,
    /// `spinner.color`: the arc, the wheel, and a Material or Lucide
    /// indicator's tint.
    pub(crate) color: Color,
    /// `spinner.ring_color`, `spinner.arc_motion`: the arc's.
    pub(crate) arc: ArcLook,
    /// `colors.window.foreground`: a freedesktop indicator's `currentColor`.
    pub(crate) current_color: Color,
    /// `spinner.period_ms`: the period of what turns; where `None` an
    /// indicator's own, a turn a second ([`PERIOD`]) for the rest.
    pub(crate) period: Option<Duration>,
    /// `spinner.fade`.
    pub(crate) fade: Option<Motion>,
    /// `spinner.ignores_motion`, where stated `true`.
    pub(crate) ignores_motion: bool,
}

impl Spinner {
    /// [`crate::spinner()`] of `look`, `busy_icon` loading the role icon
    /// `StatusBusy` at a size.
    pub(crate) fn of_look(
        look: Look,
        icon_set: IconSet,
        icon_theme: Option<&str>,
        busy_icon: impl FnOnce(Option<u32>) -> Option<IconData>,
    ) -> Self {
        let color = match icon_set {
            IconSet::Material | IconSet::Lucide => Some(look.color),
            IconSet::Freedesktop => Some(look.current_color),
            _ => None,
        };
        let period = look.period.unwrap_or(PERIOD);
        let drawn = match look.wanted {
            Wanted::Indicator => load_icon_indicator(icon_set, icon_theme)
                .and_then(|anim| drawn(&anim, icon_set, color, look.period)),
            Wanted::Icon => busy_icon(loaded_size(look.diameter))
                .and_then(|icon| Frame::of(&icon, icon_set, None))
                .map(|frame| Drawn::Spin { frame, period }),
            Wanted::Spokes(wheel) => Some(Drawn::Wheel(wheel)),
            Wanted::Arc => None,
        };
        Self {
            drawn: drawn.unwrap_or(Drawn::Arc),
            diameter: look.diameter,
            room: look.room.unwrap_or(look.diameter),
            sizes: look.sizes,
            stroke_width: look.stroke_width,
            color: look.color,
            arc: look.arc,
            period,
            fade: look.fade,
            ignores_motion: look.ignores_motion,
            running: true,
        }
    }

    /// Whether it draws the busy icon or the icon set's indicator; `false`
    /// where it draws the arc or the wheel of spokes.
    #[must_use]
    pub fn is_indicator(&self) -> bool {
        matches!(self.drawn, Drawn::Frames { .. } | Drawn::Spin { .. })
    }

    /// Whether the spinner [`Self::view`] makes with this `reduce_motion`
    /// turns, and so needs a redraw while it shows: under reduced motion only
    /// where the theme states that it goes on (`spinner.ignores_motion`), and
    /// never one told that nothing runs ([`Self::running`]) that is gone at
    /// once. One that fades out turns until it is gone, which the spinner,
    /// made anew for each view, cannot tell: an application that follows this
    /// stops its timer the delay and the duration of `spinner.fade` after it
    /// has stopped the spinner.
    #[must_use]
    pub fn is_moving(&self, reduce_motion: bool) -> bool {
        let shows = self.running || (self.fade.is_some() && !reduce_motion);
        shows && self.turns(reduce_motion)
    }

    /// Whether what it draws turns while it shows.
    fn turns(&self, reduce_motion: bool) -> bool {
        !reduce_motion || self.ignores_motion
    }

    /// Whether it shows that something runs, as it does unless told: `false`
    /// fades it out over `spinner.fade` and keeps its room empty, `true` again
    /// fades it in. An application that leaves the element out of its view
    /// takes it away at once, its room with it.
    ///
    /// ```rust,ignore
    /// // In view():
    /// self.spinner.clone().running(self.loading).view(start.elapsed(), reduce_motion)
    /// ```
    #[must_use]
    pub fn running(self, running: bool) -> Self {
        Self { running, ..self }
    }

    /// Render the spinner `elapsed` into its animation, without its fade when
    /// `reduce_motion` is `true` (pass `resolved.context.motion != MotionPreference::Full`),
    /// and then held still unless the theme states that it goes on
    /// ([`Self::is_moving`]).
    #[must_use]
    pub fn view<'a, Message, Renderer>(
        &self,
        elapsed: Duration,
        reduce_motion: bool,
    ) -> Element<'a, Message, Theme, Renderer>
    where
        Message: 'a,
        Renderer: iced_core::svg::Renderer
            + iced_core::image::Renderer<Handle = iced_core::image::Handle>
            + geometry::Renderer
            + 'a,
    {
        Element::new(self.shown(elapsed, reduce_motion))
    }

    /// The element of [`Spinner::view`].
    fn shown(&self, elapsed: Duration, reduce_motion: bool) -> Shown {
        let moving = self.turns(reduce_motion);
        // Held still, all but the arc stand as they start.
        let elapsed = if moving { elapsed } else { Duration::ZERO };
        let picture = match &self.drawn {
            Drawn::Frames { frames, frame_ms } => {
                let index = frame_index(elapsed, *frame_ms, frames.len());
                frames.get(index).cloned().map(Picture::Still)
            }
            Drawn::Spin { frame, .. } if !moving => Some(Picture::Still(frame.clone())),
            Drawn::Spin { frame, period } => Some(Picture::Turned(
                frame.clone(),
                Radians(turned(elapsed, *period)),
            )),
            Drawn::Wheel(wheel) => Some(Picture::Wheel(Turned {
                wheel: wheel.clone(),
                color: self.color,
                turned: turned(elapsed, self.period),
            })),
            Drawn::Arc => None,
        };
        Shown {
            picture: picture.unwrap_or_else(|| {
                let at = self.arc.at(
                    (self.color, self.stroke_width),
                    Some(elapsed).filter(|_| moving),
                    turned(elapsed, self.period),
                );
                Picture::Arc(at)
            }),
            diameter: self.diameter,
            room: self.room,
            fade: self.fade.filter(|_| !reduce_motion),
            opacity: if self.running { 1.0 } else { 0.0 },
        }
    }
}

/// The size a system set's loader takes an icon drawn `diameter` across at;
/// `None`, the loader's own, where that is no size.
fn loaded_size(diameter: f32) -> Option<u32> {
    Some(diameter.round())
        .filter(|size| size.is_finite() && *size >= 1.0 && *size <= f32::from(u16::MAX))
        .map(|size| size as u32)
}

/// What a [`Spinner`] shows at one time of its animation.
enum Picture {
    /// An image as it is.
    Still(Frame),
    /// An image turned by an angle.
    Turned(Frame, Radians),
    /// The arc.
    Arc(Sweep),
    /// The wheel of spokes.
    Wheel(Turned),
}

/// The element [`Spinner::view`] returns: `picture`, `diameter` across,
/// centred in a square of `room`, on its way to `opacity` by `fade`.
struct Shown {
    picture: Picture,
    diameter: f32,
    room: f32,
    fade: Option<Motion>,
    opacity: f32,
}

/// What a [`Shown`] keeps from frame to frame.
#[derive(Default)]
struct Kept {
    /// The opacity and the time of the last frame; `None` before the first.
    opacity: Option<(Fade<f32>, Instant)>,
    /// The pixels of the SVG it turns.
    pixels: Cell<Option<Pixels>>,
}

/// An SVG's pixels, a square of them.
struct Pixels {
    /// The SVG's id and the side asked for.
    of: (u64, u32),
    /// `None` where it cannot be rasterised.
    handle: Option<iced_core::image::Handle>,
}

/// The scale an SVG that turns is rasterised at where no
/// [`window_scale`](crate::widgets::window_scale) states the window's. A
/// window at scale 2 draws it sharp; one at scale 1 halves it, its edges a
/// little harder on a diagonal than a picture of its own size gives, where a
/// picture for scale 1 would be blurred at 2.
const UNSTATED_SCALE: u32 = 2;

impl Pixels {
    /// `svg`'s pixels, `diameter` across at the scale stated, raised to a
    /// whole one so that a scroll by whole logical pixels ([`on_pixel`]) is
    /// one by whole pixels of these; those `kept` where they are the same.
    /// `None` where `diameter` is no size.
    fn of(svg: &iced_core::svg::Handle, diameter: f32, kept: Option<Self>) -> Option<Self> {
        let scale = match crate::scale::stated() {
            Some(scale) => scale.ceil(),
            None => UNSTATED_SCALE as f32,
        };
        let of = (svg.id(), loaded_size((diameter * scale).ceil())?);
        if let Some(kept) = kept.filter(|kept| kept.of == of) {
            return Some(kept);
        }
        let handle = match svg.data() {
            iced_core::svg::Data::Bytes(bytes) => rasterize_svg(bytes, of.1)
                .ok()
                .and_then(|image| to_image_handle(&image)),
            iced_core::svg::Data::Path(_) => None,
        };
        Some(Self { of, handle })
    }
}

/// `at` moved to a whole number of an image's pixels, each `pixel` across, and
/// a 64th of one past it: iced_tiny_skia 0.14.1 cuts an image's place down to
/// a whole number of them (`src/raster.rs`, `Pipeline::draw`) while it turns
/// the image about the middle of the place given, so one between two pixels
/// would circle instead of turn. The place it cuts has the page's scroll in
/// it, a whole number of logical pixels (iced_widget 0.14.2
/// `src/scrollable.rs`, `State::translation`), which no widget is told.
fn on_pixel(at: f32, pixel: f32) -> f32 {
    ((at / pixel).round() + 1.0 / 64.0) * pixel
}

impl Shown {
    /// The picture not turned, `diameter` across, at `own`, its opacity
    /// before the one drawn at now.
    fn picture<'a, Renderer>(&self, own: f32) -> Element<'a, (), Theme, Renderer>
    where
        Renderer: iced_core::svg::Renderer
            + iced_core::image::Renderer<Handle = iced_core::image::Handle>
            + geometry::Renderer
            + 'a,
    {
        let size = Length::Fixed(self.diameter);
        let opacity = own * crate::opacity::current();
        match &self.picture {
            Picture::Still(Frame::Svg(handle)) | Picture::Turned(Frame::Svg(handle), _) => {
                own_colors_at(handle.clone(), Some(self.diameter), Some(own))
            }
            Picture::Still(Frame::Image(handle)) | Picture::Turned(Frame::Image(handle), _) => {
                iced_widget::image(handle.clone())
                    .width(size)
                    .height(size)
                    .opacity(opacity)
                    .into()
            }
            Picture::Arc(sweep) => iced_widget::canvas(sweep.at_opacity(opacity))
                .width(size)
                .height(size)
                .into(),
            Picture::Wheel(wheel) => iced_widget::canvas(Turned {
                color: wheel.color.scale_alpha(opacity),
                ..wheel.clone()
            })
            .width(size)
            .height(size)
            .into(),
        }
    }

    /// Draws `frame` turned by `angle` about the middle of the square of
    /// `diameter` at `at`, whole also where a corner of it leaves the square;
    /// `false` where its pixels cannot be had. An SVG is turned as its pixels:
    /// iced_tiny_skia 0.14.1 turns none but shrinks it (`src/vector.rs`,
    /// `Pipeline::draw` takes the transform's cosine for the picture's
    /// scale).
    fn draw_turned<Renderer>(
        &self,
        renderer: &mut Renderer,
        (frame, rotation): (&Frame, Radians),
        kept: &Cell<Option<Pixels>>,
        (at, opacity): (Point, f32),
        viewport: &Rectangle,
    ) -> bool
    where
        Renderer: iced_core::image::Renderer<Handle = iced_core::image::Handle>,
    {
        let handle = match frame {
            Frame::Image(handle) => Some(handle.clone()),
            Frame::Svg(svg) => {
                let pixels = Pixels::of(svg, self.diameter, kept.take());
                let handle = pixels.as_ref().and_then(|pixels| pixels.handle.clone());
                kept.set(pixels);
                handle
            }
        };
        let Some((handle, size)) =
            handle.and_then(|handle| renderer.measure_image(&handle).map(|size| (handle, size)))
        else {
            return false;
        };
        let (width, height) = (size.width as f32, size.height as f32);
        let pixel = self.diameter / width.max(height);
        let size = Size::new(width * pixel, height * pixel);
        let at = Point::new(
            on_pixel(at.x + (self.diameter - size.width) / 2.0, pixel),
            on_pixel(at.y + (self.diameter - size.height) / 2.0, pixel),
        );
        renderer.draw_image(
            iced_core::Image {
                handle,
                filter_method: iced_core::image::FilterMethod::Linear,
                rotation,
                border_radius: iced_core::border::Radius::default(),
                opacity,
                snap: false,
            },
            Rectangle::new(at, size),
            *viewport,
        );
        true
    }
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for Shown
where
    Renderer: iced_core::svg::Renderer
        + iced_core::image::Renderer<Handle = iced_core::image::Handle>
        + geometry::Renderer,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Kept>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Kept::default())
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fixed(self.room), Length::Fixed(self.room))
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::atomic(limits, self.room, self.room)
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        _layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _renderer: &Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _viewport: &Rectangle,
    ) {
        let Event::Window(window::Event::RedrawRequested(now)) = event else {
            return;
        };
        let Some(kept) = state_mut::<Kept>(tree) else {
            return;
        };
        let (fade, last) = kept
            .opacity
            .get_or_insert_with(|| (Fade::new(0.0, *now), *now));
        fade.go(self.opacity, self.fade, *now);
        *last = *now;
        fade.request_frames(*now, shell);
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
        let Some(kept) = state_of::<Kept>(tree) else {
            return;
        };
        let own = match &kept.opacity {
            Some((fade, now)) if self.fade.is_some() => fade.look(*now),
            _ => self.opacity,
        }
        .clamp(0.0, 1.0);
        let opacity = own * crate::opacity::current();
        if opacity <= 0.0 {
            return;
        }
        let bounds = layout.bounds();
        let inset = (self.room - self.diameter) / 2.0;
        let at = Point::new(bounds.x + inset, bounds.y + inset);
        if let Picture::Turned(frame, angle) = &self.picture
            && self.draw_turned(
                renderer,
                (frame, *angle),
                &kept.pixels,
                (at, opacity),
                viewport,
            )
        {
            return;
        }
        let picture = self.picture::<Renderer>(own);
        let node = layout::Node::new(Size::new(self.diameter, self.diameter)).move_to(at);
        picture.as_widget().draw(
            &Tree::new(&picture),
            renderer,
            theme,
            style,
            Layout::new(&node),
            cursor,
            viewport,
        );
    }
}

/// What draws `anim`, an indicator of `set`, its SVG frames coloured in
/// `color` as `set` colours them, one that turns doing so once per `period`,
/// its own where `None`; `None` where no frame can be drawn or the
/// animation is of a kind this crate does not know.
fn drawn(
    anim: &AnimatedIcon,
    set: IconSet,
    color: Option<Color>,
    period: Option<Duration>,
) -> Option<Drawn> {
    if anim.frame_list().is_some() {
        let frames = animated_frames_to_svg_handles_for(set, anim, color)?;
        return Some(Drawn::Frames {
            frames: frames.handles.into_iter().map(Frame::Svg).collect(),
            frame_ms: frames.frame_duration_ms,
        });
    }
    match (anim.icon(), anim.animation()) {
        (Some(icon), Some(&TransformAnimation::Spin { duration_ms })) => Some(Drawn::Spin {
            frame: Frame::of(icon, set, color)?,
            period: period.unwrap_or_else(|| Duration::from_millis(u64::from(duration_ms.get()))),
        }),
        _ => None,
    }
}

/// The frame shown `elapsed` into an animation of `count` frames, each
/// `frame_ms` long, looping.
fn frame_index(elapsed: Duration, frame_ms: NonZeroU32, count: usize) -> usize {
    let Ok(count) = u128::try_from(count) else {
        return 0;
    };
    let frame_ms = u128::from(frame_ms.get());
    let cycle = frame_ms.saturating_mul(count);
    elapsed
        .as_millis()
        .checked_rem(cycle)
        .and_then(|position| position.checked_div(frame_ms))
        .and_then(|index| usize::try_from(index).ok())
        .unwrap_or(0)
}

/// How far round what turns is `elapsed` into its animation, in radians
/// clockwise: a turn every `period`, above zero, the turns counted in f64,
/// whose fraction keeps nanoseconds for years, where an f32 of the whole time
/// loses them as it grows.
fn turned(elapsed: Duration, period: Duration) -> f32 {
    let turns = elapsed.as_secs_f64() / period.as_secs_f64();
    turns.fract() as f32 * TAU
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "a test fails by panicking"
)]
mod tests {
    use super::*;
    #[cfg(all(target_os = "linux", feature = "system-icons"))]
    use crate::icon_fixture::Child;
    #[cfg(feature = "material-icons")]
    use crate::icons::to_svg_handle;
    use crate::widgets::{Timed, Window};

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    /// The 0.8.0 model's preset `preset`, resolved light or dark.
    fn resolved(preset: native_theme::Preset, dark: bool) -> native_theme::ResolvedTheme {
        let ctx = if dark {
            native_theme::ThemeContext::dark()
        } else {
            native_theme::ThemeContext::light()
        };
        native_theme::Theme::preset(preset).resolve(&ctx)
    }

    #[test]
    fn frames_loop_one_per_frame_duration() {
        let frame_ms = NonZeroU32::new(42).unwrap();
        let at = |ms| frame_index(Duration::from_millis(ms), frame_ms, 24);
        assert_eq!(at(0), 0);
        assert_eq!(at(41), 0);
        assert_eq!(at(42), 1);
        assert_eq!(at(42 * 24 - 1), 23);
        assert_eq!(at(42 * 24), 0);
        assert_eq!(frame_index(Duration::from_millis(5), frame_ms, 0), 0);
    }

    /// Fourteen days and 50 ms in, the arc is a twentieth of a turn round:
    /// the phase comes from the sub-second nanoseconds, not an f32 of the
    /// seconds, whose step at 1.2e6 s is 0.125 s.
    #[test]
    fn the_arc_turns_exactly_two_weeks_in() {
        let start = turned(Duration::from_millis(1_209_600_050), PERIOD);
        assert!(
            (start - 0.05 * TAU).abs() < 1e-4,
            "expected 0.05·TAU, got {start}"
        );
    }

    /// A stated period turns the arc once per period: 300 ms into a 1200 ms
    /// period it is a quarter turn round, where the unstated period, a turn
    /// a second, has it three tenths round; a spinner of a look with no
    /// period turns a turn a second.
    #[test]
    fn the_arc_turns_once_per_stated_period() -> TestResult {
        let at = Duration::from_millis(1_200 * 1_000 + 300);
        let stated = Duration::from_millis(1_200);
        let quarter = turned(at, stated);
        assert!((quarter - 0.25 * TAU).abs() < 1e-4, "got {quarter}");
        let unstated = turned(at, PERIOD);
        assert!((unstated - 0.3 * TAU).abs() < 1e-4, "got {unstated}");
        let mut r = resolved(native_theme::Preset::KdeBreeze, false);
        r.spinner.period_ms = None;
        assert_eq!(crate::spinner_look(&r)?.period, None);
        let spinner = crate::spinner(&r, IconSet::SfSymbols, None)?;
        assert_eq!(spinner.period, PERIOD);
        r.spinner.period_ms = Some(1_200.0);
        let spinner = crate::spinner(&r, IconSet::SfSymbols, None)?;
        assert_eq!(spinner.period, stated);
        r.spinner.period_ms = Some(0.0);
        assert_eq!(
            crate::spinner_look(&r).err(),
            Some(crate::Unmapped("spinner.period_ms"))
        );
        Ok(())
    }

    /// A stated period turns an indicator that turns; one unstated leaves it
    /// its own.
    #[test]
    fn a_stated_period_turns_a_turning_indicator() {
        let svg = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 8 8"/>"#;
        let own = NonZeroU32::new(1_000).unwrap();
        let anim = AnimatedIcon::transform(
            IconData::Svg(svg.as_bytes().to_vec().into()),
            TransformAnimation::Spin { duration_ms: own },
        );
        let stated = Duration::from_secs(2);
        for (stated, want) in [(None, Duration::from_secs(1)), (Some(stated), stated)] {
            match drawn(&anim, IconSet::Freedesktop, None, stated) {
                Some(Drawn::Spin { period, .. }) => assert_eq!(period, want),
                other => panic!("a turned image, drawn as {other:?}"),
            }
        }
    }

    const SIDE: f32 = 36.0;

    /// The element of `spinner` in a window of its own, `SIDE` wide.
    fn shown(spinner: &Spinner, elapsed: u64, still: bool) -> Result<Timed<'static>, String> {
        Timed::new(
            spinner.view(Duration::from_millis(elapsed), still),
            Size::new(SIDE, SIDE),
        )
    }

    /// The darkest channel of the frame `ms` ms in.
    fn darkest(window: &mut Timed<'_>, ms: u64) -> u8 {
        let frame = window.at(ms, mouse::Cursor::Unavailable);
        let side = SIDE as u32;
        (0..side)
            .flat_map(|y| (0..side).map(move |x| (x, y)))
            .flat_map(|at| frame.px(at))
            .min()
            .unwrap_or(u8::MAX)
    }

    /// Under kde-breeze the spinner fades in over `spinner.fade`, 100 ms
    /// ease-out cubic (kde-more.md K68): half the time in, at 0.875 of its
    /// opacity; whole at the end, when it asks for no further frame. Stopped,
    /// it fades out the same way and keeps its room.
    #[test]
    fn the_spinner_fades_in_over_its_fade_and_out_again() -> TestResult {
        let r = resolved(native_theme::Preset::KdeBreeze, false);
        let spinner = crate::spinner(&r, IconSet::SfSymbols, None)?;
        // Its first frame is 1 s before the times counted.
        let mut window = shown(&spinner, 0, false)?;
        let whole = darkest(&mut window, 0);
        assert!(whole < 60, "the spinner is drawn: {whole}");
        assert!(!window.redraw);
        let part = |shown: u8| f32::from(u8::MAX - shown) / f32::from(u8::MAX - whole);

        let stopped = spinner.clone().running(false);
        window.window.rebuild(stopped.view(Duration::ZERO, false));
        assert_eq!(darkest(&mut window, 100), whole, "stopping starts whole");
        assert!(window.redraw);
        let half = part(darkest(&mut window, 150));
        assert!((half - 0.125).abs() < 0.02, "fading out: {half}");
        assert_eq!(darkest(&mut window, 200), u8::MAX, "faded out");
        assert!(!window.redraw);
        assert_eq!(window.window.node.size(), Size::new(SIDE, SIDE));

        window.window.rebuild(spinner.view(Duration::ZERO, false));
        assert_eq!(darkest(&mut window, 300), u8::MAX, "starting begins empty");
        let half = part(darkest(&mut window, 350));
        assert!((half - 0.875).abs() < 0.02, "fading in: {half}");
        assert_eq!(darkest(&mut window, 400), whole);
        Ok(())
    }

    /// A spinner's first frame is its fade's start; one held still is whole
    /// at once.
    #[test]
    fn a_still_spinner_does_not_fade() -> TestResult {
        let r = resolved(native_theme::Preset::KdeBreeze, false);
        let spinner = crate::spinner(&r, IconSet::SfSymbols, None)?;
        for (still, drawn) in [(false, false), (true, true)] {
            let mut window =
                Window::new(spinner.view(Duration::ZERO, still), Size::new(SIDE, SIDE))?;
            let handled = window.redraw_at(Instant::now());
            let ink = window
                .shot(1.0)
                .as_chunks::<4>()
                .0
                .iter()
                .any(|[red, ..]| *red < 200);
            assert_eq!(ink, drawn, "still {still}");
            assert_eq!(handled.redraw, !still);
        }
        Ok(())
    }

    /// The busy icon of the theme's kind, `process-working-symbolic`
    /// (kde-more.md K68, K69): drawn `spinner.diameter` across in the middle
    /// of `spinner.room`, turned once in `spinner.period_ms`, so a quarter
    /// round 500 ms in, and not turned where it is held still. The theme is a
    /// fixture in a child process ([`crate::icon_fixture`]), its icon a bar
    /// along the top edge.
    #[cfg(all(target_os = "linux", feature = "system-icons"))]
    #[test]
    fn the_busy_icon_turns_in_the_middle_of_its_room() -> TestResult {
        const NAME: &str = "spinner::tests::the_busy_icon_turns_in_the_middle_of_its_room";
        if crate::icon_fixture::in_child() {
            let r = resolved(native_theme::Preset::KdeBreeze, false);
            let spinner = crate::spinner(&r, IconSet::Freedesktop, Some("busy"))?;
            assert!(spinner.is_indicator());
            let ink = |elapsed, still| -> Result<Vec<(u32, u32)>, String> {
                let mut window = shown(&spinner, elapsed, still)?;
                let frame = window.at(0, mouse::Cursor::Unavailable);
                let side = SIDE as u32;
                Ok((0..side)
                    .flat_map(|y| (0..side).map(move |x| (x, y)))
                    .filter(|at| frame.px(*at)[0] < 128)
                    .collect())
            };
            let bar = |from: (u32, u32), to: (u32, u32)| -> Vec<(u32, u32)> {
                (from.1..to.1)
                    .flat_map(|y| (from.0..to.0).map(move |x| (x, y)))
                    .collect()
            };
            // 32 across from (2, 2), the bar the top 8 of it; a quarter turn
            // clockwise brings the top to the right.
            assert_eq!(ink(0, false)?, bar((2, 2), (34, 10)));
            assert_eq!(ink(500, false)?, bar((26, 2), (34, 34)));
            assert_eq!(ink(500, true)?, bar((2, 2), (34, 10)));
            let none = crate::spinner(&r, IconSet::Freedesktop, Some("no-such-icon-theme"))?;
            assert!(!none.is_indicator(), "a theme without the icon: the arc");
            return Ok(());
        }
        crate::icon_fixture::run(NAME, Child::kde("no-such-icon-theme"), |icons| {
            crate::icon_fixture::write_scalable_theme(
                icons,
                "busy",
                &[(
                    "process-working-symbolic",
                    r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path fill="currentColor" d="M0 0h16v4H0z"/></svg>"##,
                )],
            )
        })?;
        Ok(())
    }

    /// The share of the physical pixel `(x, y)` of a window at `scale` that a
    /// bar covers, 16 by 4 from (4, 4) of a picture 24 across, turned by
    /// `turns` about the picture's middle at `(middle, middle)`.
    fn covered((x, y): (u32, u32), scale: f32, middle: f32, turns: f32) -> f32 {
        const PARTS: u32 = 16;
        let (sin, cos) = (turns * TAU).sin_cos();
        let part =
            |at: u32, part: u32| (at as f32 + (part as f32 + 0.5) / PARTS as f32) / scale - middle;
        let inside = (0..PARTS * PARTS)
            .filter(|n| {
                let (x, y) = (part(x, n % PARTS), part(y, n / PARTS));
                let (x, y) = (x * cos + y * sin + 12.0, y * cos - x * sin + 12.0);
                (4.0..20.0).contains(&x) && (4.0..8.0).contains(&y)
            })
            .count();
        inside as f32 / (PARTS * PARTS) as f32
    }

    /// An SVG that turns is drawn turned about its middle and as large at
    /// every angle, whether the window's scale is stated or not: at an eighth
    /// and a quarter of a turn each pixel is the bar's share of it, and over a
    /// whole turn the ink's amount stays and its middle goes round the
    /// picture's; in a scrolled page too, the scroll no whole number of
    /// pixels at scale 1.25. The limits are over what both renderers give: at
    /// a whole scale stated 0.087 of a pixel's share, 3.2 % of the ink and
    /// 0.054 of a pixel off the middle, else 0.355, 6.0 % and 0.123.
    #[test]
    fn an_svg_turns_about_its_middle_at_its_size() -> TestResult {
        let bar = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="M4 4h16v4H4z"/></svg>"#;
        let shown = |turns: f32| Shown {
            picture: Picture::Turned(
                Frame::Svg(iced_core::svg::Handle::from_memory(bar.as_bytes())),
                Radians(turns * TAU),
            ),
            diameter: 24.0,
            room: 36.0,
            fade: None,
            opacity: 1.0,
        };
        // The picture's middle is 18 in, the room's.
        let centre = 18.0;
        for (scale, stated, scrolled) in [
            (1.0_f32, true, None),
            (1.25, true, None),
            (1.25, true, Some(33.0)),
            (2.0, true, None),
            (1.0, false, None),
            (1.25, false, Some(33.0)),
            (2.0, false, None),
        ] {
            let side = (SIDE * scale).round() as u32;
            let element = |turns| {
                let picture = Element::<(), Theme, iced::Renderer>::new(shown(turns));
                let content = match scrolled {
                    Some(by) => iced_widget::scrollable(iced_widget::column![
                        iced_widget::space().height(by),
                        picture,
                        iced_widget::space().height(SIDE),
                    ])
                    .direction(iced_widget::scrollable::Direction::Vertical(
                        iced_widget::scrollable::Scrollbar::hidden(),
                    ))
                    .id("page")
                    .into(),
                    None => picture,
                };
                crate::widgets::window_scale(stated.then_some(scale), content)
            };
            let mut window = Window::new(element(0.0), Size::new(SIDE, SIDE))?;
            if let Some(by) = scrolled {
                window.operate(&mut iced_core::widget::operation::scrollable::scroll_to(
                    iced_core::widget::Id::new("page"),
                    iced_core::widget::operation::scrollable::AbsoluteOffset {
                        x: None,
                        y: Some(by),
                    },
                ));
            }
            let (most_sum, most_off, most_ink) = if stated && scale.fract() == 0.0 {
                (0.05, 0.1, 0.1)
            } else {
                (0.1, 0.2, 0.4)
            };
            let whole = 16.0 * 4.0 * scale * scale;
            let steps = 48_u32;
            for step in 0..steps {
                let turns = step as f32 / steps as f32;
                let what =
                    format!("scale {scale}, stated {stated}, {scrolled:?}, {step} of {steps}");
                window.rebuild(element(turns));
                let shot = window.shot(scale);
                let ink: Vec<f32> = shot
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .map(|[red, ..]| 1.0 - f32::from(*red) / f32::from(u8::MAX))
                    .collect();
                assert_eq!(ink.len(), (side * side) as usize);
                let at = |n: usize| (n as u32 % side, n as u32 / side);
                let sum: f32 = ink.iter().sum();
                let part = sum / whole;
                assert!((part - 1.0).abs() < most_sum, "{what}: {sum} of {whole}");
                let middle = |axis: fn((u32, u32)) -> u32| {
                    let moment: f32 = ink
                        .iter()
                        .enumerate()
                        .map(|(n, ink)| ink * (axis(at(n)) as f32 + 0.5))
                        .sum();
                    moment / sum / scale
                };
                // The bar's middle is 6 above the picture's.
                let (sin, cos) = (turns * TAU).sin_cos();
                let off = (middle(|(x, _)| x) - (centre + 6.0 * sin))
                    .hypot(middle(|(_, y)| y) - (centre - 6.0 * cos));
                assert!(off * scale < most_off, "{what}: {off} off");
                if step == 6 || step == 12 {
                    let worst = ink
                        .iter()
                        .enumerate()
                        .map(|(n, ink)| (ink - covered(at(n), scale, centre, turns)).abs())
                        .fold(0.0_f32, f32::max);
                    assert!(worst < most_ink, "{what}: {worst}");
                }
            }
        }
        Ok(())
    }

    /// The pixels of an SVG that turns are made once for a size.
    #[test]
    fn an_svg_is_rasterised_once_for_its_size() {
        let svg = iced_core::svg::Handle::from_memory(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 8 8"><path d="M0 0h8v8H0z"/></svg>"#
                .as_bytes(),
        );
        let id = |pixels: &Pixels| pixels.handle.as_ref().map(iced_core::image::Handle::id);
        let first = Pixels::of(&svg, 24.0, None).unwrap();
        let made = id(&first);
        assert!(made.is_some());
        let again = Pixels::of(&svg, 24.0, Some(first)).unwrap();
        assert_eq!(id(&again), made);
        let larger = Pixels::of(&svg, 25.0, Some(again)).unwrap();
        assert_ne!(id(&larger), made);
    }

    /// An SVG that cannot be rasterised is tried once for a size.
    #[test]
    fn a_broken_svg_is_tried_once_for_its_size() {
        let broken = iced_core::svg::Handle::from_memory(b"<svg".as_slice());
        let failed = Pixels::of(&broken, 24.0, None).unwrap();
        assert!(failed.handle.is_none());
        let whole = iced_core::image::Handle::from_rgba(1, 1, vec![0; 4]);
        let kept = Pixels {
            handle: Some(whole.clone()),
            ..failed
        };
        let again = Pixels::of(&broken, 24.0, Some(kept)).unwrap();
        assert_eq!(again.handle.map(|handle| handle.id()), Some(whole.id()));
    }

    /// Each kind draws its own: none the set's indicator, an icon the role's,
    /// an arc the arc.
    #[cfg(feature = "material-icons")]
    #[test]
    fn each_kind_draws_its_own() -> TestResult {
        use native_theme::SpinnerKind;
        let mut r = resolved(native_theme::Preset::KdeBreeze, false);
        let mut drawn = |kind| -> crate::Mapped<Drawn> {
            r.spinner.kind = kind;
            Ok(crate::spinner(&r, IconSet::Material, None)?.drawn)
        };
        assert!(matches!(drawn(None)?, Drawn::Frames { .. }));
        assert!(matches!(
            drawn(Some(SpinnerKind::Icon))?,
            Drawn::Spin { period, .. } if period.as_millis() == 2_000
        ));
        assert!(matches!(drawn(Some(SpinnerKind::Arc))?, Drawn::Arc));
        Ok(())
    }

    #[test]
    fn a_set_without_an_indicator_draws_the_arc() -> TestResult {
        let r = resolved(native_theme::Preset::KdeBreeze, false);
        for set in [IconSet::SfSymbols, IconSet::SegoeFluent] {
            assert!(!crate::spinner(&r, set, None)?.is_indicator(), "{set:?}");
        }
        assert!(
            !crate::spinner(&r, IconSet::Freedesktop, Some("no-such-icon-theme"))?.is_indicator(),
            "a freedesktop theme without a spinner draws the arc, never the system's"
        );
        Ok(())
    }

    /// A theme whose spinner is only `process-working-symbolic`, as GNOME's
    /// (platform-facts.md §2.23), draws it in `colors.window.foreground`, not the
    /// black usvg gives an unset `currentColor`. The theme is a fixture in a
    /// child process ([`crate::icon_fixture`]).
    #[cfg(all(target_os = "linux", feature = "system-icons"))]
    #[test]
    fn a_symbolic_freedesktop_indicator_is_drawn_in_the_text_colour()
    -> Result<(), Box<dyn std::error::Error>> {
        const NAME: &str =
            "spinner::tests::a_symbolic_freedesktop_indicator_is_drawn_in_the_text_colour";
        if crate::icon_fixture::in_child() {
            let mut r = resolved(native_theme::Preset::Adwaita, true);
            r.spinner.kind = None;
            let spinner = crate::spinner(&r, IconSet::Freedesktop, Some("symbolic-only"))?;
            let Drawn::Spin {
                frame: Frame::Svg(handle),
                ..
            } = &spinner.drawn
            else {
                panic!(
                    "the symbolic indicator is not a turned SVG: {:?}",
                    spinner.drawn
                );
            };
            let iced_core::svg::Data::Bytes(bytes) = handle.data() else {
                panic!("the frame is not in memory");
            };
            let svg = std::str::from_utf8(bytes)?;
            let c = r
                .colors
                .window
                .foreground
                .ok_or("adwaita states its window text colour")?;
            let [red, green, blue, _] = c.to_srgb8();
            let hex = format!("#{red:02x}{green:02x}{blue:02x}");
            assert!(
                !svg.contains("currentColor") && svg.contains(&hex),
                "{hex}: {svg}"
            );
            return Ok(());
        }
        // The system's icon theme is one that does not exist, so only the
        // theme the test names holds the indicator.
        crate::icon_fixture::run(NAME, Child::kde("no-such-icon-theme"), |icons| {
            crate::icon_fixture::write_scalable_theme(
                icons,
                "symbolic-only",
                &[(
                    "process-working-symbolic",
                    r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path fill="#2e3436" d="M0 0h16v16H0z"/></svg>"##,
                )],
            )
        })?;
        Ok(())
    }

    #[cfg(feature = "material-icons")]
    #[test]
    fn material_draws_its_frames_in_the_spinner_colour() -> TestResult {
        let r = resolved(native_theme::Preset::Material3, true);
        let spinner = crate::spinner(&r, IconSet::Material, None)?;
        let Some(anim) = load_icon_indicator(IconSet::Material, None) else {
            panic!("material-icons is on, yet Material has no indicator");
        };
        let tint = crate::to_color(r.spinner.color);
        let expected = to_svg_handle(anim.first_frame(), Some(tint));
        match &spinner.drawn {
            Drawn::Frames { frames, frame_ms } => {
                assert_eq!(frames.len(), anim.frame_list().map_or(0, |l| l.len()));
                assert_eq!(Some(*frame_ms), anim.frame_duration_ms());
                match (frames.first(), expected) {
                    (Some(Frame::Svg(first)), Some(expected)) => assert_eq!(first, &expected),
                    other => panic!("the first frame is not the recoloured SVG: {other:?}"),
                }
            }
            other => panic!("Material's indicator is frames, drawn as {other:?}"),
        }
        Ok(())
    }
}
