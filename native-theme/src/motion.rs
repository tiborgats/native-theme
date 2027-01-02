//! Motion: transitions and their timing curves, the motion tokens, the
//! dialog's entrance and a theme change, the text caret and the UI timings.

/// A property transition of a part.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(deny_unknown_fields)
)]
pub struct Transition {
    /// The duration, in milliseconds.
    pub duration_ms: u32,
    /// The delay before it starts, in milliseconds.
    pub delay_ms: u32,
    /// The timing curve.
    pub timing: Timing,
}

/// A timing curve.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case", deny_unknown_fields)
)]
pub enum Timing {
    /// Linear.
    #[default]
    Linear,
    /// A cubic Bézier curve through `(0, 0)`, `(x1, y1)`, `(x2, y2)`, `(1, 1)`.
    CubicBezier(f32, f32, f32, f32),
    /// A damped spring, let go one unit short of its rest at no speed:
    /// `mass·x″ + damping·x′ + stiffness·x = 0`, read in seconds from the
    /// transition's start, whatever its `duration_ms`. At `duration_ms` the
    /// run ends and the look stands at its target, wherever the spring is.
    /// A theme states there the time its platform ends the spring
    /// (libadwaita: `estimated-duration`); a shorter one cuts it short.
    Spring {
        /// The mass.
        mass: f32,
        /// The stiffness.
        stiffness: f32,
        /// The damping.
        damping: f32,
    },
    /// A step function of this many steps: `Steps(n)` is `floor(n * t) / n`
    /// for t below 1, and 1 at t = 1; applied to the progress in either
    /// direction, so a falling progress is rounded down too and shows 0 once
    /// it falls below 1 / n, before its duration ends (KDE's Breeze, fitted to
    /// the recorded frames: a leaving fade's last change at about 97 of 100
    /// ms). At least 1: `Steps(0)` draws no curve, and a theme file stating
    /// it is refused.
    Steps(u16),
    /// Sine ease-in-out.
    SineInOut,
    /// Exponential ease-out.
    ExpoOut,
    /// Quadratic ease-in-out: a constant acceleration up to the half, then
    /// the same deceleration (Qt's `QEasingCurve::InOutQuad`).
    QuadInOut,
    /// Quartic ease-out: `1 - (1 - t)^4` (Qt's `QEasingCurve::OutQuart`).
    QuartOut,
}

impl Timing {
    /// How far a motion of `duration_ms` along this curve has gone once
    /// `part` of its time has passed: 0 at the start, 1 from the end on, and
    /// past both in between where a Bézier or a spring overshoots. Only a
    /// spring reads `duration_ms`. `None` where its numbers draw no curve: a
    /// Bézier whose `x1` or `x2` lies outside `0.0..=1.0` (CSS Easing
    /// Functions Level 1: no function of time), a spring whose mass or
    /// stiffness is not positive or whose damping is negative, no steps, a
    /// number that is not finite.
    #[must_use]
    pub fn eased(self, part: f64, duration_ms: f64) -> Option<f64> {
        let t = part.clamp(0.0, 1.0);
        let gone = match self {
            Self::Linear => t,
            Self::CubicBezier(x1, y1, x2, y2) => {
                let points = [x1, y1, x2, y2];
                let drawn = points.iter().all(|value| value.is_finite())
                    && [x1, x2].iter().all(|x| (0.0..=1.0).contains(x));
                return drawn.then(|| bezier(points.map(f64::from), t));
            }
            Self::Spring {
                mass,
                stiffness,
                damping,
            } => {
                let drawn = [mass, stiffness, damping].iter().all(|v| v.is_finite())
                    && mass > 0.0
                    && stiffness > 0.0
                    && damping >= 0.0;
                let of = [mass, stiffness, damping].map(f64::from);
                return drawn.then(|| {
                    if t >= 1.0 {
                        1.0
                    } else {
                        spring(of, t * duration_ms / 1000.0)
                    }
                });
            }
            Self::Steps(0) => return None,
            Self::Steps(_) if t >= 1.0 => 1.0,
            Self::Steps(steps) => (t * f64::from(steps)).floor() / f64::from(steps),
            Self::SineInOut => (1.0 - (std::f64::consts::PI * t).cos()) / 2.0,
            Self::ExpoOut if t >= 1.0 => 1.0,
            Self::ExpoOut => 1.0 - 2f64.powf(-10.0 * t),
            Self::QuadInOut if t < 0.5 => 2.0 * t * t,
            Self::QuadInOut => 1.0 - (2.0 - 2.0 * t).powi(2) / 2.0,
            Self::QuartOut => 1.0 - (1.0 - t).powi(4),
        };
        Some(gone)
    }
}

/// The height of the Bézier curve through `(0, 0)`, `(x1, y1)`, `(x2, y2)`
/// and `(1, 1)` where it stands at `x`, by halving the interval its
/// parameter lies in: `x1` and `x2` in `0.0..=1.0`, so one parameter gives
/// `x`.
fn bezier([x1, y1, x2, y2]: [f64; 4], x: f64) -> f64 {
    if x <= 0.0 || x >= 1.0 {
        return x;
    }
    let along = |p1: f64, p2: f64, s: f64| {
        let r = 1.0 - s;
        3.0 * r * r * s * p1 + 3.0 * r * s * s * p2 + s * s * s
    };
    let (mut low, mut high) = (0.0, 1.0);
    for _ in 0..40 {
        let mid = (low + high) / 2.0;
        if along(x1, x2, mid) < x {
            low = mid;
        } else {
            high = mid;
        }
    }
    along(y1, y2, (low + high) / 2.0)
}

/// Where a damped spring let go one unit short of its rest, at no speed,
/// stands `seconds` later, as a share of the way to its rest.
fn spring([mass, stiffness, damping]: [f64; 3], seconds: f64) -> f64 {
    let omega = (stiffness / mass).sqrt();
    let zeta = damping / (2.0 * (stiffness * mass).sqrt());
    let left = if zeta < 1.0 {
        let damped = omega * (1.0 - zeta * zeta).sqrt();
        (-zeta * omega * seconds).exp()
            * ((damped * seconds).cos() + zeta * omega / damped * (damped * seconds).sin())
    } else if zeta == 1.0 {
        (-omega * seconds).exp() * (1.0 + omega * seconds)
    } else {
        let root = (zeta * zeta - 1.0).sqrt();
        let (r1, r2) = (-omega * (zeta - root), -omega * (zeta + root));
        (r2 * (r1 * seconds).exp() - r1 * (r2 * seconds).exp()) / (r2 - r1)
    };
    1.0 - left
}

/// The milliseconds of `elapsed` since the start of the round of `cycle_ms`
/// it stands in; `None` for a round of no length, or whose length is not
/// finite.
pub(crate) fn within_cycle(elapsed: std::time::Duration, cycle_ms: f64) -> Option<f64> {
    (cycle_ms.is_finite() && cycle_ms > 0.0)
        .then(|| (elapsed.as_secs_f64() * 1000.0).rem_euclid(cycle_ms))
}

/// The text caret; its colour is [`ColorRoles::caret`].
///
/// [`ColorRoles::caret`]: crate::ColorRoles::caret
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct CaretSpec {
    /// The width, in logical pixels; `None` where unstated.
    pub width: Option<f32>,
    /// How long the caret shows in a blink, in milliseconds; at least 1
    /// where `Some`; `None` where unstated (the toolkit's default applies).
    pub blink_on_ms: Option<u32>,
    /// How long it hides in a blink, in milliseconds, stated together with
    /// `blink_on_ms`; `Some(0)` is a steady caret that does not blink.
    pub blink_off_ms: Option<u32>,
    /// After how long it stops blinking, in milliseconds; at least 1 where
    /// `Some`; `None` where it blinks indefinitely or this is unstated. It
    /// counts from the focus, and again from what a field's
    /// [`caret_typing`](crate::InputWidget::caret_typing) says puts the end
    /// off.
    pub blink_timeout_ms: Option<u32>,
    /// How long each edge of a blink fades, linearly, in milliseconds, within
    /// the blink's two times: the caret fades out over the last `fade_ms` of
    /// `blink_on_ms` and in over the last `fade_ms` of `blink_off_ms`, a time
    /// shorter than that as a whole. `None` where unstated, `Some(0)` where
    /// the caret goes and comes at once. Read only where both times are
    /// stated: elsewhere it has no effect. A theme file states the fade
    /// ([`CaretPatch`](crate::CaretPatch)) but not the two times, which come
    /// from the preset or the system.
    pub fade_ms: Option<u32>,
    /// The shape; `None` where unstated.
    pub shape: Option<CaretShape>,
    /// Whether a focused read-only field draws the caret; `None` where
    /// unstated (the toolkit's own).
    pub shown_in_read_only: Option<bool>,
    /// How the caret shows the direction of the text where a line holds both
    /// directions; `None` where unstated (the toolkit's own).
    pub direction_mark: Option<CaretDirectionMark>,
}

/// How the caret marks the text's direction in a line that holds both
/// directions ([`CaretSpec::direction_mark`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// no `Default`: the type stands only in `Option` fields, where a default would be an invented value
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize),
    serde(rename_all = "snake_case")
)]
pub enum CaretDirectionMark {
    /// Qt's: one caret at every position, never a second one at a
    /// direction boundary, which in a line of both directions carries a
    /// small flag at its top pointing toward the text's direction at its
    /// position; a line of Latin alone draws none. At the boundary the
    /// caret stands where the text before it ends and the flag points that
    /// text's way. The flag's device pixels, in the caret's colour, `s` the
    /// stem's left column and `t` its top row, columns inclusive:
    ///
    /// * **Scale 1**, toward the right a hollow `>` 2 px beyond the stem:
    ///   (s + 1, t + 1), (s + 2, t + 2), (s + 1, t + 3); toward the left its
    ///   mirror.
    /// * **Scale 2** (a stem 2 px wide), toward the right a filled wedge
    ///   3 px beyond the stem: row t − 1 columns s − 1 to s; t: s − 1 to
    ///   s + 1; t + 1: s to s + 2; t + 2: s to s + 3; t + 3 and t + 4: s to
    ///   s + 4; t + 5: s to s + 3; t + 6: s to s + 2; t + 7 and t + 8: s − 1
    ///   to s + 1. Toward the left a hollow `<` 4 px beyond it: t − 1: s;
    ///   t: s − 1 to s + 1; t + 1: s − 2 to s + 1; t + 2: s − 3, s − 2, s,
    ///   s + 1; t + 3 and t + 4: s − 4, s − 3, s, s + 1; t + 5: s − 3, s − 2,
    ///   s, s + 1; t + 6: s − 2 to s + 1; t + 7: s − 1 to s + 1.
    ///
    /// (kde-more.md K808, probe Q36: a `QLineEdit` and a `QTextEdit`
    /// holding Latin and Hebrew, every position, light and dark; the plain
    /// Latin line's caret with no flag, K804.)
    ///
    /// Where the flag points (K1031, probe Q46: a left-to-right and a
    /// right-to-left paragraph of Latin and Hebrew in a `QTextEdit` and a
    /// `QPlainTextEdit`, every one of their 40 positions, reached by code
    /// and by the arrow keys alike, 319 of 320 positions): against the
    /// paragraph's direction only where the characters on both sides of the
    /// caret are resolved against it, a letter in its own direction and a
    /// space between two letters of one direction in theirs, any other space
    /// in the paragraph's; elsewhere the paragraph's way. At the text's end
    /// it points the way of the text before it (K808: left after "abc אבג"
    /// in a left-to-right line; K1031's paragraphs end in their own
    /// direction). A wrapped paragraph's flags are those of the same
    /// paragraph on one line (159 of 160 positions); the one other, a
    /// `QPlainTextEdit`'s caret at the end of a wrapped line, drew its
    /// rightward flag without its tip pixel, which is not explained.
    ///
    /// Where a line wraps after a space (K1093 to K1095, probe Q49: 12
    /// breaks in six paragraphs, both editors): the position after the
    /// space is drawn only at the next line's start, never at the wrapped
    /// line's end, and End on the wrapped line stops before the space. Its
    /// x is the start of the next word's run (a Latin run's left end, a
    /// Hebrew run's right end) where the space takes that word's direction;
    /// where the space takes the paragraph's and the next word is against
    /// it, the line's full width in a left-to-right paragraph and the far
    /// end of the leading Latin word in a right-to-left one. K1031's flag
    /// rule holds at every break; the missing tip pixel came again at a
    /// second break, both a `QPlainTextEdit`'s rightward flag at the line's
    /// full width (x 112 in a viewport 116 wide), still not explained.
    ///
    /// A wholly right-to-left paragraph (K1093, K1094: probe Q49's P4, all
    /// Hebrew, in both editors, wrapped and on one line) follows the same
    /// rule at the positions read there, each side of its two breaks (14 and
    /// 15, 29 and 30): its flags point left, the paragraph's way.
    ///
    /// Not measured: fractional scales; a wholly right-to-left paragraph's
    /// other positions; Arabic; Qt's visual cursor movement.
    QtFlag,
}

/// The shape of the text caret.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// no `Default`: the type stands only in `Option` fields, where a default would be an invented value
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize),
    serde(rename_all = "snake_case")
)]
pub enum CaretShape {
    /// A vertical bar.
    Bar,
    /// A block over a character.
    Block,
    /// A line under a character.
    Underline,
}

/// Timings of the user interface. Each is `None` where neither the preset
/// nor the live system states it; the toolkit's own value then applies.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct UiTimings {
    /// The delay before a tooltip shows, in milliseconds.
    pub tooltip_show_ms: Option<u32>,
    /// How long a tooltip stays, in milliseconds.
    pub tooltip_hide_ms: Option<u32>,
    /// The time a tooltip of a long text stays beyond
    /// [`tooltip_hide_ms`](Self::tooltip_hide_ms); `None` where no source
    /// states one: a tooltip of any length then stays `tooltip_hide_ms`.
    /// Read only where `tooltip_hide_ms` is stated.
    pub tooltip_hide_per_char: Option<TooltipCharTime>,
    /// The window within which a further tooltip shows after
    /// [`tooltip_reshow_delay_ms`](Self::tooltip_reshow_delay_ms) in place of
    /// [`tooltip_show_ms`](Self::tooltip_show_ms), in milliseconds, counted
    /// from the moment [`tooltip_reshow_from`](Self::tooltip_reshow_from)
    /// names.
    pub tooltip_reshow_ms: Option<u32>,
    /// From when [`tooltip_reshow_ms`](Self::tooltip_reshow_ms) counts, read
    /// only where that is stated. `None` where no source states it: a
    /// connector then counts from the moment the last tooltip was shown, as
    /// [`TooltipReshowFrom::Shown`] does.
    pub tooltip_reshow_from: Option<TooltipReshowFrom>,
    /// Within [`tooltip_reshow_ms`](Self::tooltip_reshow_ms), the delay
    /// after which a further tooltip shows, in milliseconds.
    pub tooltip_reshow_delay_ms: Option<u32>,
    /// How long a tooltip stays after the pointer has left its control, in
    /// milliseconds. `macos-tahoe` states 265, read on a tooltip that had
    /// stood for 3.4 s; AppKit keeps one that came half a second before for
    /// 540 to 600 ms (MAC-64.7), which one number cannot say.
    pub tooltip_linger_ms: Option<u32>,
    /// How long an open menu, and the list of a drop-down that is no text
    /// field, stays after a click ran one of its items, in milliseconds: then
    /// it goes by its exit transition. The item runs at the button's release,
    /// not after the wait. Any other closing, and an open submenu, goes
    /// without it. `None` where no source states it: at once.
    pub menu_linger_ms: Option<u32>,
    /// The double-click interval, in milliseconds.
    pub double_click_ms: Option<u32>,
    /// The distance a press must move to start a drag, in logical pixels,
    /// measured by [`drag_rule`](Self::drag_rule); `None` where no source
    /// states it: a connector then keeps its toolkit's own distance and
    /// rule.
    ///
    /// kde-breeze states it, 10 without a reader (K83), and adwaita, 8
    /// (gnome.md E25), each the session's setting with one; so do windows-11
    /// (windows.md E87) and the macOS presets, 3 on macOS 15 and 26, where a
    /// move of 4 starts the drag (EVENTS-3.1, MAC-62.5).
    pub drag_threshold_px: Option<f32>,
    /// How a press's move is measured against
    /// [`drag_threshold_px`](Self::drag_threshold_px), read only where that
    /// is stated. `None` where no source states it: a connector then takes
    /// [`DragRule::Manhattan`] for a stated distance.
    pub drag_rule: Option<DragRule>,
    /// How far the pointer may move between the two presses of a double
    /// click, on each axis, in logical pixels: a second press at most this
    /// far from the first horizontally and at most this far vertically,
    /// within [`double_click_ms`](Self::double_click_ms), is a double click,
    /// one farther on either axis a click of its own (measured on KDE at the
    /// corner, K724: (5, 5) a double click, (5, 6) and (6, 1) not; at scale 2
    /// in logical pixels on both axes). `None` where no source states it: the
    /// toolkit's own. Of the bundled presets two state it. `kde-breeze`: Qt's
    /// 5 px, measured on KDE, which none of the kdeglobals and `kcminputrc`
    /// keys tried changes; the KDE reader reads Qt's `QT_DBL_CLICK_DIST`,
    /// which does, as Qt reads it: at 0 only a second press on the same pixel
    /// is a double click, and a negative value acts as 0 (K725), so it is
    /// stated 0. `windows-11`: 2 px, half of the rectangle round the first
    /// press, 4 wide, whose width the Windows reader reads (`SM_CXDOUBLECLK`;
    /// windows.md E131).
    pub double_click_distance_px: Option<f32>,
    /// The delay before an overlay scroll bar hides, in milliseconds.
    pub scrollbar_auto_hide_ms: Option<u32>,
    /// The delay before a hovered submenu opens, in milliseconds.
    pub menu_hover_open_ms: Option<u32>,
    /// How long an open submenu stays open after the pointer left its row
    /// for another row of the same menu, in milliseconds; entering the
    /// submenu, or returning to its row, keeps it open. The row under the
    /// pointer is highlighted at once, and where it has a submenu of its own
    /// that one opens after [`menu_hover_open_ms`](Self::menu_hover_open_ms)
    /// in place of the open one. `None` where no source states it: the
    /// toolkit's own rule.
    pub menu_hover_close_ms: Option<u32>,
    /// The delay before a held key repeats, in milliseconds.
    pub key_repeat_delay_ms: Option<u32>,
    /// The interval of a repeating key, in milliseconds.
    pub key_repeat_interval_ms: Option<u32>,
    /// How long after the press a number field's held arrow steps again, in
    /// milliseconds; the first step is at the press. Not scaled by the
    /// animations' speed. `None` where no source states it: a held arrow
    /// steps once.
    pub spin_repeat_delay_ms: Option<u32>,
    /// The interval of the further steps of a number field's held arrow, in
    /// milliseconds, after
    /// [`spin_repeat_delay_ms`](Self::spin_repeat_delay_ms); read only where
    /// that is stated, and `None` as it says. The repeat stops where the
    /// pointer leaves the arrow and at the range's end; the pointer on the
    /// other arrow steps the other way.
    pub spin_repeat_interval_ms: Option<u32>,
    /// What a list or a table view waits beyond
    /// [`double_click_ms`](Self::double_click_ms) before it scrolls a
    /// pressed, partly shown row whole, in milliseconds; `None` where no
    /// source states it (the toolkit's own rule).
    /// [`row_reveal_wait_ms`](Self::row_reveal_wait_ms) adds the two. Of the
    /// bundled presets only `kde-breeze` states it: 100, KDE's measured wait
    /// (probe Q6, kde-more.md K503: the scroll comes on a coarse Qt timer of
    /// the interval + 100 ms started at the press, at the intervals 250, 400
    /// and 900, 333 to 371, 475 to 527 and 950 to 1052 ms after the press;
    /// K362).
    pub row_reveal_extra_ms: Option<u32>,
    /// Whether a mouse press on a control held however long still clicks at
    /// its release inside the control: `Some(true)` where it does, with no
    /// time limit; `None` where no source states it (the toolkit's own
    /// limit). Of the bundled presets `adwaita` (gnome.md E25), `kde-breeze`
    /// and the macOS presets state it: Qt's push button, tool button and check
    /// box click once at every hold of 0.1, 1, 3 and 10 s released inside
    /// (kde-more.md K759: 96 of 96 holds, real X input, light and dark, scales
    /// 1 and 2), AppKit's push button and check box at the same holds
    /// (measured/macos-rows.md F2I-6.1).
    pub long_press_clicks: Option<bool>,
    /// How a tab slides into its place while the tabs of a bar are dragged
    /// to a new order; `None` where no source states it (the toolkit's
    /// own). Its duration is that of a tab passed by the dragged one, which
    /// slides by the dragged tab's width into the dragged tab's old slot;
    /// at the release the dragged tab slides from where it was dropped into
    /// its slot over the duration times the distance over its width, on the
    /// same curve. Of the bundled presets only `kde-breeze` states it: 250
    /// ms, Qt's `QEasingCurve::InOutQuad` ([`Timing::QuadInOut`]), no delay
    /// (kde-more.md K1178, probe Q64, a movable `QTabBar`, light and dark,
    /// scale 1: InOutQuad alone fits every one of 36 slides within 1 px, the
    /// duration fitted per case to 241.7 to 258.3, 246.5 to 247.8 and 251.7
    /// to 256.8 ms in one run and 243.8 to 257.1, 247.4 to 251.0 and 244.9
    /// to 256.2 ms in the other, 250 their round figure; K1179: the release
    /// slides of 9 distances and widths each hold 250 × distance / width,
    /// InOutQuad fitting 104 of 108). The preset states it under the motion
    /// setting as its other transitions: 0 ms under
    /// [`MotionPreference::None`](crate::MotionPreference::None) or an
    /// animation scale of 0, the duration times the scale otherwise; K1178
    /// read it at the default speed alone, with no changed
    /// `AnimationDurationFactor`. How the look of the drag is drawn is
    /// the tab bar's interaction's
    /// ([`TabInteraction::QTabBar`](crate::TabInteraction::QTabBar)).
    pub tab_slide: Option<Transition>,
}

impl UiTimings {
    /// The wait after a press on a partly shown row of a list or a table
    /// before the view scrolls that row whole, counted from the press, in
    /// milliseconds: the double-click interval plus
    /// [`row_reveal_extra_ms`](Self::row_reveal_extra_ms) (under KDE 100 ms,
    /// probe Q6, K503: about 350, 500 and 1000 ms at the intervals 250, 400
    /// and 900, on Qt's coarse timer, ± 5 %). A coarse timer fires at its
    /// deadline moved toward the nearest whole multiple of a step of the
    /// monotonic clock, by at most 5 % of the interval either way, so never
    /// earlier than the deadline less 5 % (kde-more.md K1064: the step 100 ms for 300 and 1100 ms, 500
    /// ms for 500 ms; other intervals' step not read). The wait has no
    /// second delay: the scroll lies within 1 ms of such a timer of the
    /// interval + 100 started at the press, later only where the event loop
    /// is busy (K1067: 144 of 180 presses, the rest up to 123 ms late under
    /// load). A further press that is no double click starts the wait anew
    /// (K1066); a double click on the row ends it with nothing scrolled.
    ///
    /// `None` where [`double_click_ms`](Self::double_click_ms) or
    /// [`row_reveal_extra_ms`](Self::row_reveal_extra_ms) is not stated: the
    /// toolkit's own rule.
    #[must_use]
    pub fn row_reveal_wait_ms(&self) -> Option<u32> {
        self.double_click_ms
            .zip(self.row_reveal_extra_ms)
            .map(|(ms, extra)| ms.saturating_add(extra))
    }
}

/// How the pointer's move from a press is measured against
/// [`UiTimings::drag_threshold_px`]. Both start the drag once the move is
/// greater than the distance, not at a move of exactly the distance, and
/// both measure where the pointer is, not the path it travelled.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// no `Default`: the type stands only in `Option` fields, where a default would be an invented value
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum DragRule {
    /// The sum |dx| + |dy| is greater than the distance, KDE's rule
    /// (measured, K544, K565, K566: a move of 1 px starts a drag at 0; at
    /// 10, (5, 5) does not and (6, 6) and (5, 6) do), compared in logical
    /// pixels (K724, measured at scale 2: at 10, device moves (21, 0),
    /// (11, 11) and (0, 21) start a drag, (20, 0) and (10, 10) do not).
    Manhattan,
    /// |dx| or |dy| alone is greater than the distance, GNOME's, Windows' and
    /// macOS 26's rule (gnome.md E57, measured: at 8, (8, 8) starts none,
    /// (9, 0) and (0, 9) do; windows.md E87; macos-rows.md MAC-62.5: at 3,
    /// (3, 3) starts none, (4, 0) and (4, 4) do).
    PerAxis,
}

/// The moment from which the time in which the next tooltip comes sooner
/// counts ([`UiTimings::tooltip_reshow_from`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// no `Default`: the type stands only in `Option` fields, where a default would be an invented value
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum TooltipReshowFrom {
    /// The moment the last tooltip was shown, KDE's (kde-more.md K98): the
    /// time may be over while that tooltip still stands.
    Shown,
    /// The moment the last tooltip closed, GNOME's (gnome-rows.md GN-92.12,
    /// measured: 500 ms, however long the tooltip had been shown) and WinUI's
    /// (windows-rows.md W-17): it cannot run out while a tooltip stands, and
    /// the time a tooltip stays after the pointer has left
    /// ([`UiTimings::tooltip_linger_ms`]) comes before it.
    Closed,
}

/// The time a tooltip stays longer for each character of a long text: it
/// stays `tooltip_hide_ms + ms × (characters − after_chars)` where it has
/// more than `after_chars`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(deny_unknown_fields)
)]
pub struct TooltipCharTime {
    /// The milliseconds added for each character beyond `after_chars`.
    pub ms: u32,
    /// How many characters add no time. A character is a UTF-16 code unit
    /// of the text as shown, without markup.
    pub after_chars: u32,
}

impl TooltipCharTime {
    /// A time of `ms` for each character beyond `after_chars`.
    #[must_use]
    pub fn new(ms: u32, after_chars: u32) -> Self {
        Self { ms, after_chars }
    }
}

/// A panel that unrolls from the edge it opened at: a menu, a drop-down's
/// list. A part of its height is cut off at the far end, the one away from
/// what opened it, and the cut runs over a transition. The panel's width, its
/// place, what it is hit by and what the keys do are the whole panel's from
/// the first frame.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(deny_unknown_fields)
)]
pub struct PanelUnroll {
    /// The part of the panel's height, `0.0..=1.0`, that is cut off when the
    /// panel begins to come, and at the end of an exit.
    pub hidden: f32,
    /// Whether the panel slides out from its opening edge, its far end first
    /// (`true`), or stands still while the cut alone moves (`false`).
    pub content_moves: bool,
    /// The cut's way: from [`hidden`](Self::hidden) to nothing as the panel
    /// comes, and back for an exit.
    pub transition: Transition,
}

impl PanelUnroll {
    /// An unrolling from `hidden` of the height cut off, over `transition`.
    #[must_use]
    pub fn new(hidden: f32, content_moves: bool, transition: Transition) -> Self {
        Self {
            hidden,
            content_moves,
            transition,
        }
    }
}

/// A panel that slides to its place as it opens: a popover, a calendar's
/// popup. It starts [`distance`](Self::distance) from its place on the side
/// of what opened it, below its anchor so much higher, above it so much
/// lower, and its size and its look do not change on the way. The fade of
/// the panel's own [`transition`](crate::PartStyle::transition) runs beside
/// it, each from the moment the panel opens.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(deny_unknown_fields)
)]
pub struct PanelSlide {
    /// How far from its place the panel starts, in logical pixels, 0 or more.
    pub distance: f32,
    /// The way from there to its place.
    pub transition: Transition,
}

impl PanelSlide {
    /// A slide of `distance` logical pixels over `transition`.
    #[must_use]
    pub const fn new(distance: f32, transition: Transition) -> Self {
        Self {
            distance,
            transition,
        }
    }
}

/// Global motion tokens of a theme. Each field is `None` where neither the
/// preset nor the platform states a value.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct MotionTokens {
    /// A fast transition.
    pub fast: Option<Transition>,
    /// The standard transition.
    pub standard: Option<Transition>,
    /// An emphasised transition.
    pub emphasized: Option<Transition>,
    /// A spring for spatial motion.
    pub spring_spatial: Option<Transition>,
    /// A spring for effects (colour, opacity).
    pub spring_effects: Option<Transition>,
    /// How a change of theme is shown.
    pub theme_change: Option<ThemeChangePolicy>,
}

/// How a dialog moves onto the screen as it opens. It names the motion
/// only; its durations and curves are the toolkit's.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum DialogEntranceStyle {
    /// Fades in while scaling up to its full size: Windows, GNOME, Material.
    ScaleFade,
    /// Fades in while rising into place from below: KDE.
    FadeRise,
    /// Fades in, without scaling or moving.
    Fade,
    /// Appears at once, without motion.
    None,
}

/// How a change of theme is shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize),
    serde(rename_all = "snake_case")
)]
pub enum ThemeChangePolicy {
    /// At once.
    Instant,
    /// A crossfade from the old theme to the new.
    Crossfade {
        /// The crossfade's duration, in milliseconds.
        duration_ms: u32,
    },
    /// The parts' transitions suspended while the theme changes.
    SuspendTransitions {
        /// How long they are suspended, in milliseconds.
        duration_ms: u32,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each curve at its start, at the half and at its end, and past both ends; a spring by its
    /// duration.
    #[test]
    fn each_timing_is_eased_by_its_curve() {
        let spring = |damping| Timing::Spring {
            mass: 1.0,
            stiffness: 100.0,
            damping,
        };
        for (timing, half) in [
            (Timing::Linear, 0.5),
            (Timing::CubicBezier(0.4, 0.0, 0.6, 1.0), 0.5),
            (Timing::CubicBezier(0.0, 0.0, 0.0, 1.0), 0.889_882),
            (spring(0.0), 0.716_338),
            (spring(20.0), 0.959_572),
            (spring(40.0), 0.717_829),
            (Timing::Steps(4), 0.5),
            (Timing::Steps(3), 1.0 / 3.0),
            (Timing::SineInOut, 0.5),
            (Timing::ExpoOut, 0.968_75),
            (Timing::QuadInOut, 0.5),
            (Timing::QuartOut, 0.9375),
        ] {
            let at = |part| timing.eased(part, 1000.0).unwrap_or(f64::NAN);
            assert!((at(0.5) - half).abs() < 1e-5, "{timing:?} {}", at(0.5));
            for (part, end) in [(-1.0, 0.0), (0.0, 0.0), (1.0, 1.0), (2.0, 1.0)] {
                assert!((at(part) - end).abs() < 1e-9, "{timing:?} at {part}");
            }
        }
    }

    /// Numbers that draw no curve give none, at no time a made-up place.
    #[test]
    fn a_timing_that_draws_no_curve_is_not_eased() {
        let spring = |mass, stiffness, damping| Timing::Spring {
            mass,
            stiffness,
            damping,
        };
        for timing in [
            Timing::CubicBezier(-0.1, 0.0, 0.5, 1.0),
            Timing::CubicBezier(0.1, 0.0, 1.5, 1.0),
            Timing::CubicBezier(0.1, f32::NAN, 0.5, 1.0),
            spring(0.0, 1.0, 1.0),
            spring(1.0, 0.0, 1.0),
            spring(1.0, 1.0, -1.0),
            spring(1.0, f32::INFINITY, 1.0),
            Timing::Steps(0),
        ] {
            for part in [0.0, 0.5, 1.0] {
                assert_eq!(timing.eased(part, 1000.0), None, "{timing:?}");
            }
        }
    }

    #[test]
    fn caret_default_states_nothing() {
        let c = CaretSpec::default();
        assert_eq!(c.width, None);
        assert_eq!(c.blink_on_ms, None);
        assert_eq!(c.blink_off_ms, None);
        assert_eq!(c.blink_timeout_ms, None);
        assert_eq!(c.fade_ms, None);
        assert_eq!(c.shape, None);
    }

    /// Probe Q6 (K503): the row reveal wait is the double-click interval plus
    /// `row_reveal_extra_ms`, about 350, 500 and 1000 ms at 250, 400 and 900 with KDE's 100;
    /// unstated where either is: an interval without the extra takes no platform's wait.
    #[test]
    fn the_row_reveal_wait_is_the_interval_and_the_extra() {
        let wait = |double_click_ms, row_reveal_extra_ms| {
            UiTimings {
                double_click_ms,
                row_reveal_extra_ms,
                ..UiTimings::default()
            }
            .row_reveal_wait_ms()
        };
        assert_eq!(wait(Some(250), Some(100)), Some(350));
        assert_eq!(wait(Some(400), Some(100)), Some(500));
        assert_eq!(wait(Some(900), Some(100)), Some(1000));
        assert_eq!(wait(Some(u32::MAX), Some(100)), Some(u32::MAX));
        assert_eq!(wait(Some(400), None), None);
        assert_eq!(wait(None, Some(100)), None);
        assert_eq!(wait(None, None), None);
    }

    #[test]
    fn timings_default_states_nothing() {
        let UiTimings {
            tooltip_show_ms,
            tooltip_hide_ms,
            tooltip_reshow_ms,
            tooltip_reshow_from,
            tooltip_reshow_delay_ms,
            tooltip_hide_per_char,
            tooltip_linger_ms,
            menu_linger_ms,
            double_click_ms,
            drag_threshold_px,
            drag_rule,
            double_click_distance_px,
            scrollbar_auto_hide_ms,
            menu_hover_open_ms,
            menu_hover_close_ms,
            key_repeat_delay_ms,
            key_repeat_interval_ms,
            spin_repeat_delay_ms,
            spin_repeat_interval_ms,
            row_reveal_extra_ms,
            long_press_clicks,
            tab_slide,
        } = UiTimings::default();
        assert_eq!(long_press_clicks, None);
        assert_eq!(tab_slide, None);
        assert_eq!(tooltip_reshow_from, None);
        assert_eq!(tooltip_hide_per_char, None);
        for ms in [
            tooltip_show_ms,
            tooltip_hide_ms,
            tooltip_reshow_ms,
            tooltip_reshow_delay_ms,
            tooltip_linger_ms,
            menu_linger_ms,
            double_click_ms,
            scrollbar_auto_hide_ms,
            menu_hover_open_ms,
            menu_hover_close_ms,
            key_repeat_delay_ms,
            key_repeat_interval_ms,
            spin_repeat_delay_ms,
            spin_repeat_interval_ms,
            row_reveal_extra_ms,
        ] {
            assert_eq!(ms, None);
        }
        assert_eq!(drag_threshold_px, None);
        assert_eq!(drag_rule, None);
        assert_eq!(double_click_distance_px, None);
    }

    #[test]
    fn motion_default_states_nothing() {
        let MotionTokens {
            fast,
            standard,
            emphasized,
            spring_spatial,
            spring_effects,
            theme_change,
        } = MotionTokens::default();
        for transition in [fast, standard, emphasized, spring_spatial, spring_effects] {
            assert_eq!(transition, None);
        }
        assert_eq!(theme_change, None);
    }

    #[cfg(feature = "serde")]
    #[test]
    fn a_spring_timing_rejects_an_unknown_key() -> Result<(), serde_json::Error> {
        let spring =
            serde_json::json!({ "spring": { "mass": 1.0, "stiffness": 2.0, "damping": 3.0 } });
        assert_eq!(
            serde_json::from_value::<Timing>(spring)?,
            Timing::Spring {
                mass: 1.0,
                stiffness: 2.0,
                damping: 3.0,
            }
        );
        let unknown = serde_json::json!({
            "spring": { "mass": 1.0, "stiffness": 2.0, "damping": 3.0, "bounce": 0.5 }
        });
        let error = serde_json::from_value::<Timing>(unknown).err();
        assert!(
            error.is_some_and(|e| e.to_string().contains("unknown field `bounce`")),
            "an unknown key of a spring timing was accepted"
        );
        Ok(())
    }
}
