//! The slider, `slider` (spec §5).

use super::{PartRules, WidgetOrigin, unstated_part};
use crate::query::StyleQuery;
use crate::style::PartStyle;

/// How a slider answers the keyboard and the pointer
/// ([`SliderWidget::interaction`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// no `Default`: the type stands only in `Option` fields, where a default would be an invented value
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum SliderInteraction {
    /// Qt's `QSlider`, as KDE runs it (Qt 6.12.1, Breeze 6.8.4):
    ///
    /// * **The keys** (kde-more.md K918), with the focus, on a horizontal
    ///   and a vertical slider alike: Right and Up one single step up, Left
    ///   and Down one down, Page Up and Page Down one page step up and down,
    ///   Home the least value and End the greatest; Ctrl, Shift and Alt
    ///   change none of them, and Plus, Minus and Space do nothing. Each key
    ///   acts at its press. From right to left (K246, K918) Left raises the
    ///   value and Right lowers it, on a vertical slider too; Up, Down, the
    ///   page keys, Home and End keep their sense.
    /// * **The wheel** (K919) acts over the slider without the focus and
    ///   gives it none. One notch (an angle of 120 eighths of a degree) is
    ///   three single steps, measured where the system's wheel lines
    ///   (`wheelScrollLines`) are 3, the only setting run (Qt's `angleDelta`:
    ///   +120 up raises the value, +120 sideways lowers it); with Ctrl or
    ///   Shift one notch is one page step. Parts of a notch add up, the value
    ///   moving by the whole steps of the sum. From right to left the same,
    ///   not mirrored. A real mouse's wheel, up and down and sideways, alone
    ///   and with Shift, acts the same, on a horizontal and a vertical slider
    ///   alike; an event with only a pixel delta (a touchpad's) moves nothing
    ///   and is not taken (K1013).
    /// * **A press** (K920) of any button, on the handle or the groove,
    ///   gives the slider the focus. A left press on the handle holds it for
    ///   dragging: on every point of the handle's square box, its corners
    ///   outside the round knob drawn included, and 1 outside the box a press
    ///   is the groove's (K1015). A left press on the groove moves one page step towards the
    ///   pointer at the press and then, while it is held, one page step after
    ///   another up to the end of the range, not stopping at the pointer;
    ///   moving the pointer does not drag, and Shift or Ctrl change nothing.
    ///   The first repeat comes 500 ms after the press and the next ones
    ///   every 50 ms, on a coarse timer, which fires within 5 % of its
    ///   interval: Qt's `QAbstractSlider` documentation gives
    ///   `setRepeatAction(action, thresholdTime = 500, repeatTime = 50)`, and
    ///   Qt's documentation of `Qt::TimerType` that coarse timers try to keep
    ///   within 5 % of the interval (K1033). Read: on an idle machine (K977)
    ///   the first repeat 475 to 479 ms after the press (median 476), the
    ///   next ones every 50 ms (the 10th percentile 49, the 90th 51 to 52);
    ///   in 100 trials (K1033, probe Q46) the first repeat 476.4 to 530.7 ms
    ///   (median 527), in 500 ± 5 % and a few ms of latency, the interval's
    ///   median 50.6 of 800; under load (K1014) the same order and the same
    ///   end.
    ///   A middle press moves the handle under the pointer and holds it for
    ///   dragging; a right press changes nothing. A vertical slider's groove
    ///   has the greatest value at its top; from right to left a press on the
    ///   groove towards the left end raises the value (K246).
    /// * **The hover** (K1113, K1114, probe Q53, light and dark, both
    ///   orientations): the handle takes its hovered look, the thumb's
    ///   `HOVER` query, wherever a press would hold it, on every point of
    ///   its square box, the corners outside the round knob drawn included,
    ///   and nowhere outside it: 1 outside the box, on the groove, the
    ///   handle is at rest though the slider is under the pointer, and the
    ///   groove has no hover look. The look fades in and out as the thumb's
    ///   fades state, from a corner as from the centre (K1116), and a
    ///   focused handle at rest already has it (K1115, K921).
    /// * **A held handle** keeps its pressed look until the release, wherever
    ///   the pointer is (K206, K921). After the release it has the focused
    ///   look, as the press gave the focus, which is the hovered one; with
    ///   the focus gone, the look at rest (K921).
    ///
    /// Not measured, and so left to the toolkit's own under this rule: the
    /// groove's repeat times in a Plasma session (K977 ran without one), a
    /// held key's repeat, and a wheel's turn routed by the window system.
    QSlider,
    /// WinUI 3's `Slider`, as WinUI 2.7.2 runs it (windows.md E145, from its
    /// source; the ring measured/windows-rows.md W-51, W-92):
    ///
    /// * **The keys**: Left and Down one step down, Right and Up one step up,
    ///   Home the least value, End the greatest. From right to left Left
    ///   raises the value and Right lowers it. Page Up and Page Down do
    ///   nothing.
    /// * **The wheel** does nothing.
    /// * **A left press** anywhere on the slider gives it the focus, whose
    ///   ring does not show, moves the handle to the pointer and drags it on
    ///   from there. A key that then moves the handle makes the ring show.
    WinUiSlider,
    /// AppKit's `NSSlider`, on macOS 15 and 26 (measured/macos-rows.md):
    ///
    /// * **The keys** (F2I-9.1, MAC-48.2): Right raises the value by 5 % of
    ///   the range, and Option changes nothing; Page Up goes to the greatest
    ///   value, Page Down to the least. On 26 Up raises it by 5 % and Down
    ///   lowers it, and Home and End do nothing (MAC-63.18).
    /// * **A press** gives no focus (F2F-2.1); on the groove it takes the knob
    ///   to the pointer, at the press (MAC-63.18, on 26).
    ///
    /// Not measured, and so left to the toolkit's own under this rule: Left.
    NsSlider,
    /// GTK 4's `GtkScale` (gnome-rows.md GN-92.6, GN-93.1 to GN-93.3). Its
    /// step and its page are two amounts the application gives; a scale from
    /// 0 to 100 by steps of 1 has GTK's own page of 10.
    ///
    /// * **The keys**: Tab gives it the focus. Right, Up and `+` raise the
    ///   value by the step, Left, Down and `-` lower it; Page Up raises it by
    ///   the page, Page Down lowers it; Home goes to the least value, End to
    ///   the greatest. From right to left Left raises and Right lowers, and
    ///   the other keys stay as they are.
    /// * **With Ctrl** the arrows, `+` and `-` go by the page in place of the
    ///   step. Ctrl+Page Up goes one page towards the left and Ctrl+Page Down
    ///   one towards the right, so from left to right Ctrl+Page Up lowers the
    ///   value. Ctrl+Home and Ctrl+End do nothing and go on to the window.
    /// * **With Shift** no key does anything, but the `+` typed with it.
    /// * **At the range's ends** the value stops and does not wrap; a key or
    ///   a wheel step that changes nothing there is used up all the same.
    /// * **Upright** its least value is at the top: Up and Page Up lower the
    ///   value, Down and Page Down raise it, and the wheel up lowers it.
    /// * **The wheel**, with the pointer on the slider, moves the value by
    ///   the page for each step, up raising and down lowering it, from right
    ///   to left too; Ctrl and Shift change nothing. It needs no focus and
    ///   gives none, and a view around the slider does not scroll. The
    ///   sideways wheel does nothing.
    /// * **A press** with any button, on the groove or the handle, gives the
    ///   slider the focus, whose ring shows only where the last input before
    ///   the press was a key; the slider's whole box takes the press. The
    ///   left button beside the handle moves the handle to the
    ///   pointer at the press, not rounded to the step, and drags it on from
    ///   there; on the handle it moves nothing, and a drag keeps the
    ///   pointer's place on the handle.
    /// * **Shift with the left button, and the middle button**, beside the
    ///   handle, move the value one page towards the pointer; held with
    ///   Shift, again after 750 ms and then every 250 ms.
    /// * **The right button** held beside the handle moves the value slowly
    ///   towards the pointer, a twentieth of the step each frame.
    /// * **A handle held still** for 1.2 s before it is dragged goes slower
    ///   than the pointer, 13 to 14 pixels for 60.
    GtkScale,
}

/// A slider. The track's thickness is exact: `track.min_size` equals
/// `max_size` across the slider's axis; the thumb's size likewise on
/// `thumb`.
///
/// A horizontal slider follows
/// [`ThemeContext::direction`](crate::ThemeContext::direction): from right to
/// left its least value is at the right and the filled portion runs from the
/// right end to the thumb (measured on KDE, kde-more.md K246). Its keys
/// there are [`interaction`](Self::interaction)'s.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SliderWidget {
    /// Native or synthesized.
    pub origin: WidgetOrigin,
    /// A tick mark's length, in logical pixels.
    pub tick_length: f32,
    /// The length of the tick marks above a horizontal track (left of a
    /// vertical one) where the slider has none on the other side, in
    /// logical pixels; the slider is as large as with the same marks below
    /// (right of) it. `None` where no source states it: `tick_length`.
    pub tick_length_above_only: Option<f32>,
    /// The opacity of the disabled slider; `None` where no source states it.
    /// A part for which the theme states a disabled colour of its own, other
    /// than the enabled one, is drawn in that colour as stated and not faded
    /// again; the opacity fades every other part, those drawn as one group.
    pub disabled_opacity: Option<f32>,
    /// How the slider answers the keyboard and the pointer: its keys, its
    /// wheel, the focus a press gives and a held thumb's look; `None` where
    /// no source states it (the toolkit's own). A connector runs the stated
    /// model whatever the slider's look, and where it is `None` leaves them
    /// to the toolkit's own slider, whatever that toolkit does (of the
    /// audited toolkits' sliders, iced's `slider` steps by Up and Down only
    /// while the pointer is over it, steps by Ctrl and the wheel and sets
    /// the default by Command and a press; egui's and gpui's were not
    /// recorded).
    pub interaction: Option<SliderInteraction>,
    pub(crate) track: PartRules,
    pub(crate) active_track: PartRules,
    pub(crate) thumb: PartRules,
    pub(crate) thumb_dot: PartRules,
    pub(crate) tick: PartRules,
    pub(crate) container: PartRules,
}

/// The parts of a slider for one query.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SliderParts {
    /// The whole track.
    pub track: PartStyle,
    /// The track's filled portion, up to the thumb.
    pub active_track: PartStyle,
    /// The handle.
    pub thumb: PartStyle,
    /// The dot in the handle.
    pub thumb_dot: PartStyle,
    /// A tick mark.
    pub tick: PartStyle,
    /// The box of the whole control.
    pub container: PartStyle,
}

impl SliderWidget {
    /// A slider of these rule sets and metrics.
    pub(crate) fn new(
        origin: WidgetOrigin,
        track: PartRules,
        active_track: PartRules,
        thumb: PartRules,
        tick: PartRules,
        tick_length: f32,
        disabled_opacity: Option<f32>,
    ) -> Self {
        Self {
            origin,
            tick_length,
            tick_length_above_only: None,
            disabled_opacity,
            interaction: None,
            track,
            active_track,
            thumb,
            thumb_dot: unstated_part(),
            tick,
            container: unstated_part(),
        }
    }

    /// A slider that states nothing: every part's base style empty, no rule,
    /// the tick length its type's default, no disabled opacity.
    pub(crate) fn unstated(origin: WidgetOrigin) -> Self {
        Self::new(
            origin,
            unstated_part(),
            unstated_part(),
            unstated_part(),
            unstated_part(),
            f32::default(),
            None,
        )
    }

    /// Whether the slider is the platform's own control.
    #[must_use]
    pub fn is_native(&self) -> bool {
        self.origin == WidgetOrigin::Native
    }

    /// The track's style for `query`.
    #[must_use]
    pub fn track(&self, query: impl Into<StyleQuery>) -> PartStyle {
        self.track.eval(&query.into())
    }

    /// The filled portion's style for `query`.
    #[must_use]
    pub fn active_track(&self, query: impl Into<StyleQuery>) -> PartStyle {
        self.active_track.eval(&query.into())
    }

    /// The handle's style for `query`.
    #[must_use]
    pub fn thumb(&self, query: impl Into<StyleQuery>) -> PartStyle {
        self.thumb.eval(&query.into())
    }

    /// The style for `query` of the dot in the middle of the handle, drawn
    /// over the [`thumb`](Self::thumb) and asked with its flags: its colour
    /// is the `fill`, its size in each state the `min_size`, which the
    /// `max_size` equals. Where it states no fill, the handle has no dot.
    #[must_use]
    pub fn thumb_dot(&self, query: impl Into<StyleQuery>) -> PartStyle {
        self.thumb_dot.eval(&query.into())
    }

    /// A tick mark's style for `query`: its colour is the `fill`, and its
    /// width, the line's thickness along the slider's axis, its `min_size`
    /// on that axis, width and height on screen as every size: the first
    /// for a horizontal slider, the second for a vertical one (`None` where
    /// no source states it).
    #[must_use]
    pub fn tick(&self, query: impl Into<StyleQuery>) -> PartStyle {
        self.tick.eval(&query.into())
    }

    /// The style of the box of the whole control for `query`. A
    /// [`Ring`](crate::FocusKind::Ring) in its `focus` lies round this box;
    /// one on the [`thumb`](Self::thumb) round the handle alone.
    #[must_use]
    pub fn container(&self, query: impl Into<StyleQuery>) -> PartStyle {
        self.container.eval(&query.into())
    }

    /// Every part's style for `query`.
    #[must_use]
    pub fn parts(&self, query: impl Into<StyleQuery>) -> SliderParts {
        let query = query.into();
        SliderParts {
            track: self.track.eval(&query),
            active_track: self.active_track.eval(&query),
            thumb: self.thumb.eval(&query),
            thumb_dot: self.thumb_dot.eval(&query),
            tick: self.tick.eval(&query),
            container: self.container.eval(&query),
        }
    }
}
