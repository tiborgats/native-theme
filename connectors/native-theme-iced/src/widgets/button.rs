//! [`Button`]: a push button in the theme's look that takes the keyboard
//! focus, draws the theme's shadow under it and its icon in each state's
//! colour; [`text_icon`], an icon in the text colour round it, and
//! [`own_colors_icon`], one in its own.

mod answers;
mod arrow_box;
mod beside;
mod even;
mod spaced;
mod titled;

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

use iced_core::layout::{self, Layout};
use iced_core::renderer;
use iced_core::svg;
use iced_core::widget::operation::Focusable as _;
use iced_core::widget::{self, Operation, Tree, tree};
use iced_core::{
    Clipboard, Element, Event, Length, Padding, Rectangle, Shell, Size, Theme, Vector, Widget,
    image, keyboard, mouse, overlay, touch, window,
};
use iced_widget::button::{Status, Style};
use native_theme::fonts::{MnemonicControl, MnemonicControlKind, MnemonicEffect};
use native_theme::{
    ButtonQuery, IconStated, IconStyle, PartStated, PartStyle, ResolvedTheme, ShadowLayer, Stroke,
    StyleQuery, ToolbarButtonFocus, WidgetState,
};

pub(crate) use self::answers::{AnswerRule, ButtonAnswers, KeyPress, takes_tab};
use self::arrow_box::ArrowBox;
use self::even::EvenBox;
use super::mark::MarkPaint;
use super::mnemonic::{Disabled, MnemonicLine, Spot, owner, publishes};
use super::row::{Dim, part_opacity};
use super::text_field::{state_mut, state_of};
use crate::fade::{PartFade, PartMoves};
use crate::focus_ring::{Focus, RingLook, Stays, UnderlineLook, lines_stay, rings_stay, text_box};
use crate::mapping::borders::{line_or_none, stroke_width};
use crate::opacity::ink;
use crate::paint::form::Form;
use crate::paint::{Look, paint_part, shadows_of};
use crate::toolkit::styles::{Line, painted};
use crate::{LineAlign, Mapped, RingHomes, part_ring_look};

/// A style function of iced's button.
type StyleFn<'a> = Box<dyn Fn(&Theme, Status) -> Style + 'a>;

/// A menu title's style function, told whether the title's menu is open.
type OpenStyleFn<'a> = Box<dyn Fn(&Theme, Status, bool) -> Style + 'a>;

/// What a menu's title on its way from one look to the next is drawn by:
/// whether its menu is open, and its style with it open or not; and what it
/// calls where it asks for the next frame, which the bar's open menus drop.
pub(crate) struct Opens<'a> {
    pub(crate) is: Box<dyn Fn() -> bool + 'a>,
    pub(crate) style: OpenStyleFn<'a>,
    pub(crate) moves_on: Box<dyn Fn() + 'a>,
}

/// What a [`Button`] is: which of the crate's style functions draws it and
/// which part of the theme it reads beside them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ButtonKind {
    /// The plain push button: [`crate::styles::button`], checked
    /// [`crate::styles::button_toggle`]; `button.body`.
    Plain,
    /// [`crate::styles::button_primary`]; `button.body(variant=Primary)`.
    Primary,
    /// The dialog's default button, [`crate::styles::button_default`];
    /// `button.body(DEFAULT)`. Enter that no control takes presses it in a
    /// [`super::Dialog`].
    Default,
    /// [`crate::styles::button_flat`]; `button.body(variant=Flat)`.
    Flat,
    /// [`crate::styles::button_danger`];
    /// `button.body(variant=Destructive)`.
    Danger,
    /// [`crate::styles::button_success`]; `button.body`.
    Success,
    /// [`crate::styles::button_warning`]; `button.body`.
    Warning,
    /// [`crate::styles::button_link`]; `button.body(variant=Link)`.
    Link,
    /// A toolbar's button, [`crate::styles::toolbar_button`];
    /// `toolbar.button`.
    Toolbar,
}

/// Every kind.
pub(crate) const KINDS: [ButtonKind; 9] = [
    ButtonKind::Plain,
    ButtonKind::Primary,
    ButtonKind::Default,
    ButtonKind::Flat,
    ButtonKind::Danger,
    ButtonKind::Success,
    ButtonKind::Warning,
    ButtonKind::Link,
    ButtonKind::Toolbar,
];

/// The status iced's button is drawn in, as an index into a look's states.
fn status_index(status: Status) -> usize {
    match status {
        Status::Active => 0,
        Status::Hovered => 1,
        Status::Pressed => 2,
        Status::Disabled => 3,
    }
}

/// The part of the theme a kind reads.
#[derive(Clone, Copy)]
enum Source {
    /// `button.body` and `button.icon` at the query, with the flags every
    /// state adds (`DEFAULT` for the default button).
    Button(ButtonQuery, WidgetState),
    /// `toolbar.button` and `toolbar.button_icon`.
    Toolbar,
}

/// The homes of what a kind's look reads.
struct Homes {
    /// The body at rest.
    body: &'static str,
    shadows: &'static str,
    focus_color: &'static str,
    focus_width: &'static str,
    /// The body's transition and its fades.
    motion: (&'static str, &'static str),
    /// The body's margin at rest: top, right, bottom, left.
    margin: [&'static str; 4],
}

impl ButtonKind {
    fn source(self) -> Source {
        match self {
            Self::Plain | Self::Success | Self::Warning => {
                Source::Button(ButtonQuery::default(), WidgetState::NONE)
            }
            Self::Primary => Source::Button(ButtonQuery::primary(), WidgetState::NONE),
            Self::Default => Source::Button(ButtonQuery::default(), WidgetState::DEFAULT),
            Self::Flat => Source::Button(ButtonQuery::flat(), WidgetState::NONE),
            Self::Danger => Source::Button(ButtonQuery::destructive(), WidgetState::NONE),
            Self::Link => Source::Button(ButtonQuery::link(), WidgetState::NONE),
            Self::Toolbar => Source::Toolbar,
        }
    }

    /// The size its icon is asked at in the theme `r`.
    pub(super) fn icon_size(self, r: &ResolvedTheme) -> Option<u32> {
        crate::icons::asked_size(&self.source().icon(r, WidgetState::NONE))
    }

    fn homes(self) -> Homes {
        let (shadows, focus_color, focus_width) = match self {
            Self::Plain | Self::Success | Self::Warning => (
                "button.body(NONE).shadows",
                "button.body(FOCUS_VISIBLE).stroke.color",
                "button.body(FOCUS_VISIBLE).stroke.width",
            ),
            Self::Primary => (
                "button.body(NONE; variant=Primary).shadows",
                "button.body(FOCUS_VISIBLE; variant=Primary).stroke.color",
                "button.body(FOCUS_VISIBLE; variant=Primary).stroke.width",
            ),
            Self::Default => (
                "button.body(DEFAULT).shadows",
                "button.body(FOCUS_VISIBLE|DEFAULT).stroke.color",
                "button.body(FOCUS_VISIBLE|DEFAULT).stroke.width",
            ),
            Self::Flat => (
                "button.body(NONE; variant=Flat).shadows",
                "button.body(FOCUS_VISIBLE; variant=Flat).stroke.color",
                "button.body(FOCUS_VISIBLE; variant=Flat).stroke.width",
            ),
            Self::Danger => (
                "button.body(NONE; variant=Destructive).shadows",
                "button.body(FOCUS_VISIBLE; variant=Destructive).stroke.color",
                "button.body(FOCUS_VISIBLE; variant=Destructive).stroke.width",
            ),
            Self::Link => (
                "button.body(NONE; variant=Link).shadows",
                "button.body(FOCUS_VISIBLE; variant=Link).stroke.color",
                "button.body(FOCUS_VISIBLE; variant=Link).stroke.width",
            ),
            Self::Toolbar => (
                "toolbar.button(NONE).shadows",
                "toolbar.button(FOCUS_VISIBLE).stroke.color",
                "toolbar.button(FOCUS_VISIBLE).stroke.width",
            ),
        };
        Homes {
            body: match self {
                Self::Plain | Self::Success | Self::Warning => "button.body(NONE)",
                Self::Primary => "button.body(NONE; variant=Primary)",
                Self::Default => "button.body(DEFAULT)",
                Self::Flat => "button.body(NONE; variant=Flat)",
                Self::Danger => "button.body(NONE; variant=Destructive)",
                Self::Link => "button.body(NONE; variant=Link)",
                Self::Toolbar => "toolbar.button(NONE)",
            },
            shadows,
            focus_color,
            focus_width,
            motion: match self {
                Self::Plain | Self::Success | Self::Warning => {
                    ("button.body(NONE).transition", "button.body(NONE).fades")
                }
                Self::Primary => (
                    "button.body(NONE; variant=Primary).transition",
                    "button.body(NONE; variant=Primary).fades",
                ),
                Self::Default => (
                    "button.body(DEFAULT).transition",
                    "button.body(DEFAULT).fades",
                ),
                Self::Flat => (
                    "button.body(NONE; variant=Flat).transition",
                    "button.body(NONE; variant=Flat).fades",
                ),
                Self::Danger => (
                    "button.body(NONE; variant=Destructive).transition",
                    "button.body(NONE; variant=Destructive).fades",
                ),
                Self::Link => (
                    "button.body(NONE; variant=Link).transition",
                    "button.body(NONE; variant=Link).fades",
                ),
                Self::Toolbar => (
                    "toolbar.button(NONE).transition",
                    "toolbar.button(NONE).fades",
                ),
            },
            margin: match self {
                Self::Plain | Self::Success | Self::Warning => [
                    "button.body(NONE).margin.top",
                    "button.body(NONE).margin.right",
                    "button.body(NONE).margin.bottom",
                    "button.body(NONE).margin.left",
                ],
                Self::Primary => [
                    "button.body(NONE; variant=Primary).margin.top",
                    "button.body(NONE; variant=Primary).margin.right",
                    "button.body(NONE; variant=Primary).margin.bottom",
                    "button.body(NONE; variant=Primary).margin.left",
                ],
                Self::Default => [
                    "button.body(DEFAULT).margin.top",
                    "button.body(DEFAULT).margin.right",
                    "button.body(DEFAULT).margin.bottom",
                    "button.body(DEFAULT).margin.left",
                ],
                Self::Flat => [
                    "button.body(NONE; variant=Flat).margin.top",
                    "button.body(NONE; variant=Flat).margin.right",
                    "button.body(NONE; variant=Flat).margin.bottom",
                    "button.body(NONE; variant=Flat).margin.left",
                ],
                Self::Danger => [
                    "button.body(NONE; variant=Destructive).margin.top",
                    "button.body(NONE; variant=Destructive).margin.right",
                    "button.body(NONE; variant=Destructive).margin.bottom",
                    "button.body(NONE; variant=Destructive).margin.left",
                ],
                Self::Link => [
                    "button.body(NONE; variant=Link).margin.top",
                    "button.body(NONE; variant=Link).margin.right",
                    "button.body(NONE; variant=Link).margin.bottom",
                    "button.body(NONE; variant=Link).margin.left",
                ],
                Self::Toolbar => [
                    "toolbar.button(NONE).margin.top",
                    "toolbar.button(NONE).margin.right",
                    "toolbar.button(NONE).margin.bottom",
                    "toolbar.button(NONE).margin.left",
                ],
            },
        }
    }

    /// Whether `checked` gives the kind a look of its own: its style
    /// function takes it.
    fn draws_checked(self) -> bool {
        matches!(self, Self::Plain | Self::Flat | Self::Toolbar)
    }
}

impl Source {
    /// The body at `state`, asking `asked` (`NONE`: the query's default).
    fn body(self, r: &ResolvedTheme, state: WidgetState, asked: WidgetState) -> PartStyle {
        match self {
            Self::Button(query, extra) => r.button.body(query.state(state | extra).asking(asked)),
            Self::Toolbar => crate::mapping::tool_body(r, StyleQuery::new(state).asking(asked)),
        }
    }

    fn icon(self, r: &ResolvedTheme, state: WidgetState) -> IconStyle {
        match self {
            Self::Button(query, extra) => r.button.icon(query.state(state | extra)),
            Self::Toolbar => r.toolbar.button_icon(state),
        }
    }
}

/// What a [`Button`] draws in one status outside its style function.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct StateLook {
    /// The body's shadows, front to back; none where the theme states none.
    pub(crate) shadows: Arc<[ShadowLayer]>,
    /// The body's line while it holds a focus that followed a key, its
    /// stroke and width, where a rule states it for `FOCUSED`.
    pub(crate) focus_line: Option<(Line, f32)>,
    /// Where the body's line lies, which says how far its fill runs under
    /// an opaque one ([`Look::of_style`]): the part's own at the state,
    /// `Inside` where it states no line iced's border can draw.
    pub(crate) align: LineAlign,
    /// How far inside the edge the body's line's centre lies, where the
    /// part states it (`PartStyle::stroke_inset`).
    pub(crate) inset: Option<f32>,
    /// What the body's line and corners are where iced's border has no form
    /// for them.
    pub(crate) form: Form,
    /// The icon's paint: in the label's colour where the theme states none,
    /// at iced's own opacity where it states none.
    pub(crate) icon: MarkPaint,
}

/// What a [`Button`] of a kind draws outside its style function, read once
/// from the theme ([`button_look`]).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ButtonLook {
    /// Unchecked and checked, each at rest, hovered, pressed and disabled
    /// ([`status_index`]).
    pub(crate) states: [[StateLook; 4]; 2],
    /// What dims a disabled button's icon.
    icon_dim: Dim,
    /// The paint of a disabled expander header's arrow, closed and open,
    /// where the theme states a colour for it; else it is in the label's.
    arrow_off: [Option<MarkPaint>; 2],
    /// That of a pressed one's, where a rule states its colour for
    /// `PRESSED`; else the arrow keeps its own.
    arrow_pressed: [Option<MarkPaint>; 2],
    /// The opacity a disabled button's body is drawn at, unchecked and
    /// checked: 1 where its style function dims it, which a toolbar's
    /// button's (`styles::toolbar_button_undimmed`) does not.
    body_dim: [f32; 2],
    /// The icon's size, where the theme states one.
    pub(crate) icon_size: Option<f32>,
    /// The focus ring for a focus that followed no key and for one that
    /// followed a key.
    pub(crate) rings: (Option<RingLook>, Option<RingLook>),
    /// Whether the button can take the focus, which a menu's title and a
    /// toolbar's button under `Never` cannot.
    pub(crate) takes_focus: bool,
    /// What gives a toolbar's button the focus, where the theme states it
    /// (`toolbar.button_focus`): it then is a Tab stop, which Space and
    /// Enter press, under a theme that states no `button.interaction` too,
    /// and under `Tab` a press leaves the focus where it is. `None` on every
    /// other button.
    tool_focus: Option<ToolbarButtonFocus>,
    /// Whether Space presses it as `QAbstractButton` does: held down from
    /// the key's press and clicked at its release; else it acts at the
    /// press, as KDE's expander header toggles (kde-more.md K928).
    pub(crate) space_at_release: bool,
    /// Whether a press of the pointer acts at once and gives no focus, the
    /// release doing nothing, and Tab alone gives the focus, as KDE's
    /// expander header (kde-more.md K928).
    pub(crate) acts_at_press: bool,
    /// The line under the title an expander's header shows its focus by,
    /// in place of a ring, where the theme states one.
    pub(crate) underline: Option<UnderlineLook>,
    /// How the body goes from one state's look to the next's; `None` at once.
    pub(crate) moves: Option<PartMoves>,
    /// How it answers the keys and the pointer, `button.interaction` and
    /// `button.takes_tab`: as iced's own `button`, the left button alone, no
    /// key and no focus, under no rule (an expander's header toggling at a
    /// left press, which iced lacks), but where [`Self::tool_focus`] gives
    /// it the focus.
    pub(crate) answers: ButtonAnswers,
}

impl ButtonLook {
    /// What its focus's indicators take of the clock: its rings', its line's.
    fn stays(&self) -> [Stays; 2] {
        [rings_stay(self.rings), lines_stay([self.underline; 2])]
    }

    /// The look of a button that draws nothing beyond its style function
    /// and takes no focus.
    fn bare() -> Self {
        let state = StateLook {
            shadows: Arc::from([]),
            focus_line: None,
            align: LineAlign::Inside,
            inset: None,
            form: Form::default(),
            icon: MarkPaint::default(),
        };
        Self {
            states: std::array::from_fn(|_| std::array::from_fn(|_| state.clone())),
            icon_dim: Dim::default(),
            arrow_off: [None; 2],
            arrow_pressed: [None; 2],
            body_dim: [1.0; 2],
            icon_size: None,
            rings: (None, None),
            takes_focus: false,
            tool_focus: None,
            space_at_release: false,
            acts_at_press: false,
            underline: None,
            moves: None,
            answers: ButtonAnswers::TOOLKIT,
        }
    }

    fn state(&self, checked: bool, status: Status) -> Option<&StateLook> {
        self.states
            .get(usize::from(checked))
            .and_then(|states| states.get(status_index(status)))
    }
}

/// The padding of a tool button an application draws with iced's own
/// `button` and [`crate::styles::toolbar_button`], as a
/// [`ButtonKind::Toolbar`] button pads its content: each side
/// `toolbar.button(NONE).padding` states plus the button's line width
/// (kde-more.md K149: 4 inside the 1 px line), on a side it leaves unstated
/// the one `button.body(NONE).padding` states, else iced's button padding
/// ([`button_kind_padding`]). Lay the button inside
/// [`tool_button_margin`].
#[must_use]
pub fn tool_button_padding(r: &ResolvedTheme) -> Padding {
    button_kind_padding(r, ButtonKind::Toolbar)
}

/// The room round a tool button an application draws with iced's own
/// `button` ([`tool_button_padding`]), for the `container` it lays the
/// button in, so the two stand in one tool bar as a [`ButtonKind::Toolbar`]
/// button stands: `toolbar.button(NONE).margin` (kde-more.md K149: Breeze
/// draws the frame 1 inside a 34 x 34 widget). Unlike the crate's button,
/// whose margin takes the pointer as Qt's widget box does, iced's `button`
/// is hovered inside the margin alone.
///
/// # Errors
///
/// [`crate::Unmapped`] naming the side where a stated side is not a length
/// of 0 or more.
pub fn tool_button_margin(r: &ResolvedTheme) -> Mapped<Padding> {
    tool_margin(r)
}

/// The padding of a tool button that shows its icon alone, and the smallest
/// content box inside it, the floor for [`crate::at_least_axes`] round the
/// icon, for one an application draws with iced's own `button` and
/// [`crate::styles::toolbar_button`], as [`Button::icon_only`] lays one:
/// where the theme states `toolbar.image_button_width`, the button's line
/// alone at the left and the right, and the width that leaves of the
/// stated one (macos-rows.md MAC-60.59: 40 on macOS 15, 36 on 27), so that a
/// wider icon widens the button; else [`tool_button_padding`] and
/// [`button_kind_content_min_size`].
///
/// # Errors
///
/// [`crate::Unmapped`] at `toolbar.image_button_width` where the theme
/// states one that is not a length of 0 or more.
pub fn tool_button_icon_box(r: &ResolvedTheme) -> Mapped<(Padding, [Option<f32>; 2])> {
    let (padding, [width, height]) = icon_form(r)?;
    Ok((
        padding,
        [
            width.map(|w| (w - padding.x()).max(0.0)),
            height.map(|h| (h - padding.y()).max(0.0)),
        ],
    ))
}

/// The padding and the least size, padding included, of a tool button that
/// shows its icon alone ([`tool_button_icon_box`]).
fn icon_form(r: &ResolvedTheme) -> Mapped<(Padding, [Option<f32>; 2])> {
    let (_, rest) = button_kind_body(r, ButtonKind::Toolbar);
    let padding = tool_button_padding(r);
    let [width, height] = rest.min_size;
    match r.toolbar.image_button_width {
        None => Ok((padding, [width, height])),
        Some(image) if image.is_finite() && image >= 0.0 => {
            let line = crate::mapping::line_width(&rest);
            Ok((
                Padding {
                    left: line,
                    right: line,
                    ..padding
                },
                [Some(width.map_or(image, |w| w.max(image))), height],
            ))
        }
        Some(_) => Err(crate::Unmapped("toolbar.image_button_width")),
    }
}

/// The room round a `kind` button's frame inside its box, the margin a
/// [`Button`] of that kind lays its frame in, and the room round a push
/// button an application draws with iced's own `button`
/// ([`button_kind_padding`]) in that kind's style function, for the
/// `container` it lays the button in, so the two stand in one row: the
/// kind's body at rest's margin (`button.body(NONE).margin` for
/// [`ButtonKind::Plain`], `button.body(NONE; variant=Primary).margin` for
/// [`ButtonKind::Primary`], ...; [`tool_button_margin`]'s for
/// [`ButtonKind::Toolbar`]) on each side the theme states, none on a side
/// it leaves unstated (kde-more.md K262: Breeze draws the frame 1 inside
/// the box Qt sizes, a box at least 84 wide round a frame of 82). Unlike
/// the crate's button, whose margin takes the pointer as Qt's widget box
/// does, iced's `button` is hovered inside the margin alone.
///
/// # Errors
///
/// [`crate::Unmapped`] naming the side where a stated side is not a length
/// of 0 or more.
pub fn button_margin(r: &ResolvedTheme, kind: ButtonKind) -> Mapped<Padding> {
    match kind {
        ButtonKind::Toolbar => tool_margin(r),
        _ => margin_of(
            &kind.source().body(r, WidgetState::NONE, WidgetState::NONE),
            kind.homes().margin,
        ),
    }
}

/// The body at rest a `kind` [`Button`] reads its padding, least size and
/// margin from, and its home: `button.body(NONE)` for
/// [`ButtonKind::Plain`], [`ButtonKind::Success`] and
/// [`ButtonKind::Warning`], `button.body(DEFAULT)` for
/// [`ButtonKind::Default`], the variant's body for another of
/// `button.body` (`button.body(NONE; variant=Primary)`, ...),
/// `toolbar.button(NONE)` for [`ButtonKind::Toolbar`], a side of its
/// padding and the corners it leaves unstated `button.body(NONE)`'s.
#[must_use]
pub fn button_kind_body(r: &ResolvedTheme, kind: ButtonKind) -> (&'static str, PartStyle) {
    (
        kind.homes().body,
        kind.source().body(r, WidgetState::NONE, WidgetState::NONE),
    )
}

/// The padding a `kind` [`Button`] lays round its content, and the padding
/// of a push button an application draws with iced's own `button` in that
/// kind's style function, so the two are one size: inside the line of the
/// kind's body at rest ([`button_kind_body`]), each side it states plus its
/// stroke's width ([`crate::button_padding`]'s for a plain button,
/// [`tool_button_padding`] for a toolbar's); a flat or link button's each
/// stated side plus the resting framed stroke's width, its own line where
/// it draws one at rest, else `button.body(NONE)`'s, as a flat look never
/// changes the size; iced's button padding on a side the body leaves
/// unstated. A stroke per side that `Stroke::prevailing` does not reduce,
/// which iced's one border cannot draw, adds no width.
#[must_use]
pub fn button_kind_padding(r: &ResolvedTheme, kind: ButtonKind) -> Padding {
    let (_, rest) = button_kind_body(r, kind);
    match kind {
        ButtonKind::Flat | ButtonKind::Link => crate::mapping::padding_framed(
            &rest,
            &r.button.body(WidgetState::NONE),
            iced_widget::button::DEFAULT_PADDING,
        ),
        _ => crate::mapping::padding_inside(&rest, iced_widget::button::DEFAULT_PADDING),
    }
}

/// The smallest content box of a `kind` [`Button`] that shows text, and
/// the floor for [`crate::at_least_axes`] round the label of a push button an
/// application draws with iced's own `button` in that kind's style
/// function, padded by [`button_kind_padding`]: the kind's body at rest's
/// `min_size` ([`button_kind_body`]) less that padding, no less than 0, on
/// each axis it states one; `None` on an axis it leaves unstated, where
/// [`crate::at_least_axes`] puts no floor. The height alone holds for a push
/// button that shows its icon alone, [`tool_button_icon_box`]'s for a tool
/// button's ([`ButtonKind::Toolbar`]).
#[must_use]
pub fn button_kind_content_min_size(r: &ResolvedTheme, kind: ButtonKind) -> [Option<f32>; 2] {
    let (_, rest) = button_kind_body(r, kind);
    let [width, height] = rest.min_size;
    let p = button_kind_padding(r, kind);
    [
        width.map(|w| (w - p.left - p.right).max(0.0)),
        height.map(|h| (h - p.top - p.bottom).max(0.0)),
    ]
}

/// A tool button's margin, `toolbar.button(NONE).margin`: the room round
/// the box it draws, inside its widget's box, as Breeze draws a tool
/// button's frame 1 inside its 34 x 34 widget (kde-more.md K149). Each side
/// the theme states; none on a side it leaves unstated, as iced's button
/// has none.
///
/// # Errors
///
/// [`crate::Unmapped`] naming the side where a stated side is not a length
/// of 0 or more.
pub(crate) fn tool_margin(r: &ResolvedTheme) -> Mapped<Padding> {
    margin_of(
        &r.toolbar.button(WidgetState::NONE),
        ButtonKind::Toolbar.homes().margin,
    )
}

/// Where `part`'s line lies, as [`line_or_none`] reads it, which says how
/// far the fill runs under an opaque one: `Inside` where the part states no
/// line iced's one border can draw, as a style function's own line is read.
///
/// # Errors
///
/// [`crate::Unmapped`] at `home` where the part states an alignment iced
/// has no form for.
pub(crate) fn line_align_of(part: &PartStyle, home: &'static str) -> Mapped<LineAlign> {
    if !part.stated.contains(PartStated::STROKE) {
        return Ok(LineAlign::Inside);
    }
    let line = line_or_none(part, home)?;
    Ok(if line.drawn {
        line.align
    } else {
        LineAlign::Inside
    })
}

/// `part`'s margin: each side it states, none on a side it leaves
/// unstated.
///
/// # Errors
///
/// [`crate::Unmapped`] at the side's home of `homes` (top, right, bottom,
/// left) where a stated side is not a length of 0 or more.
pub(crate) fn margin_of(part: &PartStyle, homes: [&'static str; 4]) -> Mapped<Padding> {
    let [top, right, bottom, left] = homes;
    let m = &part.margin;
    let side = |bit: PartStated, v: f32, home: &'static str| {
        if !part.stated.contains(bit) {
            Ok(0.0)
        } else if v.is_finite() && v >= 0.0 {
            Ok(v)
        } else {
            Err(crate::Unmapped(home))
        }
    };
    Ok(Padding {
        top: side(PartStated::MARGIN_TOP, m.top, top)?,
        right: side(PartStated::MARGIN_RIGHT, m.right, right)?,
        bottom: side(PartStated::MARGIN_BOTTOM, m.bottom, bottom)?,
        left: side(PartStated::MARGIN_LEFT, m.left, left)?,
    })
}

/// How the header of an expander of `r` goes from one state's look to the
/// next's.
fn header_moves(r: &ResolvedTheme) -> Option<PartMoves> {
    let homes = (
        "expander.header(NONE).transition",
        "expander.header(NONE).fades",
    );
    PartMoves::of(r, homes, body_states(), |state| r.expander.header(state))
}

/// Reads the motion of an expander's header of `r` and of the box round its
/// arrow, for [`super::transitions_unmapped`].
pub(super) fn read_header_motion(r: &ResolvedTheme) {
    let _ = header_moves(r);
    let _ = ArrowBox::of(r);
}

/// What [`Button::expander_header`] reads of `r` beside its style function,
/// for the contract's walk: the focus's rings and underline, a disabled and
/// a pressed header's arrow, each closed and open, and the arrow's box.
///
/// # Errors
///
/// As [`Button::expander_header`].
#[cfg(all(test, feature = "iced_aw"))]
pub(crate) fn header_look(
    r: &ResolvedTheme,
) -> Mapped<(
    impl std::fmt::Debug,
    impl std::fmt::Debug,
    impl std::fmt::Debug,
)> {
    let header = Button::<(), iced::Renderer>::expander_header(
        r,
        |_: &Theme, _| Style::default(),
        iced_widget::space(),
        iced_widget::space(),
        0.0,
    )?;
    let look = header.look;
    Ok((
        (look.rings, look.underline),
        [look.arrow_off, look.arrow_pressed],
        header.arrow_box,
    ))
}

/// The line round a tool button of `r` that shows a text
/// ([`titled::lined`]), for the contract's walk: unchecked and checked, at
/// rest, hovered, pressed and disabled.
///
/// # Errors
///
/// As [`Button::new`].
#[cfg(all(test, feature = "iced_aw"))]
pub(crate) fn titled_lines(r: &ResolvedTheme) -> Mapped<impl std::fmt::Debug> {
    let form = KindForm::of(r, ButtonKind::Toolbar, true)?;
    let statuses = [
        Status::Active,
        Status::Hovered,
        Status::Pressed,
        Status::Disabled,
    ];
    Ok([form.style, form.checked_style]
        .map(|style| statuses.map(|status| style(&Theme::Light, status).border)))
}

/// The [`ButtonLook`] of a `kind` button of `r`: in each status, unchecked
/// and checked (`CHECKED` added for every kind), the body's shadows (a
/// link's none), the body's stroke for `FOCUS_VISIBLE` where a rule states it for `FOCUSED`
/// (`StyleQuery::asking`), the icon's colour and opacity where stated; the
/// icon's size at rest where stated; the focus ring of the body at
/// `FOCUSED` and at `FOCUS_VISIBLE` ([`part_ring_look`]); and whether it
/// takes the focus, a toolbar's button as `toolbar.button_focus` states.
///
/// # Errors
///
/// [`crate::Unmapped`] where the theme states a shadow the painter cannot
/// draw, a focused stroke or a focus ring in a form iced cannot draw.
pub(crate) fn button_look(r: &ResolvedTheme, kind: ButtonKind) -> Mapped<ButtonLook> {
    lined_look(r, kind, None)
}

/// [`button_look`] of a button whose body has `line` in each state without
/// the focus in which the theme states none ([`titled::lined`]).
fn lined_look(r: &ResolvedTheme, kind: ButtonKind, line: Option<&Stroke>) -> Mapped<ButtonLook> {
    let source = kind.source();
    let homes = kind.homes();
    let state = |flags: WidgetState| -> Mapped<StateLook> {
        let body = titled::lined(source.body(r, flags, WidgetState::NONE), line);
        let focused = source.body(r, flags | WidgetState::FOCUS_VISIBLE, WidgetState::FOCUSED);
        let focus_line = if focused.from_state.contains(PartStated::STROKE) {
            Some((
                line_or_none(&focused, homes.focus_color)?,
                stroke_width(&focused, homes.focus_width)?,
            ))
        } else {
            None
        };
        Ok(StateLook {
            // A link has no body to cast one: the theme's is a push button's.
            shadows: if kind == ButtonKind::Link {
                Arc::from([])
            } else {
                shadows_of(&body, homes.shadows)?
            },
            focus_line,
            align: line_align_of(&body, homes.body)?,
            inset: crate::paint::stroke_inset_of(&body, homes.body)?,
            form: match source {
                _ if kind == ButtonKind::Link => Form::default(),
                Source::Button(..) if flags.contains(WidgetState::DISABLED) => {
                    let on = flags.difference(WidgetState::DISABLED);
                    let rest = Form::of(&source.body(r, on, WidgetState::NONE));
                    Form::of(&body).dimmed(&rest, r.button.disabled_opacity)
                }
                // A tool bar's is faded whole ([`ButtonLook::body_dim`]).
                Source::Button(..) | Source::Toolbar => Form::of(&body),
            },
            icon: MarkPaint::of(&source.icon(r, flags)),
        })
    };
    let read = |flag: WidgetState| -> Mapped<[StateLook; 4]> {
        Ok([
            state(flag)?,
            state(WidgetState::HOVER | flag)?,
            state(WidgetState::PRESSED | flag)?,
            state(WidgetState::DISABLED | flag)?,
        ])
    };
    let rest = source.icon(r, WidgetState::NONE);
    let ring_homes = match source {
        Source::Button(..) => RingHomes::BUTTON,
        Source::Toolbar => RingHomes::TOOLBAR_BUTTON,
    };
    let ring = |flags: WidgetState| {
        part_ring_look(
            r,
            &source.body(r, flags, WidgetState::NONE),
            ring_homes,
            0.0,
        )
    };
    let off = WidgetState::DISABLED;
    let body_opacity = |state| match source {
        Source::Button(..) => Ok(1.0),
        Source::Toolbar => {
            let body = |state| titled::lined(source.body(r, state, WidgetState::NONE), line);
            part_opacity(r, off, state, body, homes.body)
        }
    };
    let tool_focus = (r.toolbar.button_focus).filter(|_| kind == ButtonKind::Toolbar);
    Ok(ButtonLook {
        states: [read(WidgetState::NONE)?, read(WidgetState::CHECKED)?],
        icon_dim: Dim::of_icon(r, off, |state| source.icon(r, state)),
        arrow_off: [None; 2],
        arrow_pressed: [None; 2],
        body_dim: [
            body_opacity(WidgetState::NONE)?,
            body_opacity(WidgetState::CHECKED)?,
        ],
        icon_size: rest.stated.contains(IconStated::SIZE).then_some(rest.size),
        rings: (
            ring(WidgetState::FOCUSED)?,
            ring(WidgetState::FOCUS_VISIBLE)?,
        ),
        takes_focus: tool_focus != Some(ToolbarButtonFocus::Never),
        tool_focus,
        space_at_release: true,
        acts_at_press: false,
        underline: None,
        moves: PartMoves::of(r, homes.motion, body_states(), |state| {
            source.body(r, state, WidgetState::NONE)
        }),
        answers: ButtonAnswers::of(r),
    })
}

/// A focus that followed a key, as a body's state has it.
const FOCUS: WidgetState = WidgetState::FOCUSED.union(WidgetState::FOCUS_VISIBLE);

/// The states a body can be in ([`ButtonWidget::flags`]).
fn body_states() -> impl Iterator<Item = WidgetState> {
    let pointed = [WidgetState::NONE, WidgetState::HOVER, WidgetState::PRESSED];
    pointed
        .into_iter()
        .flat_map(|state| [state, state | FOCUS])
        .chain([WidgetState::DISABLED])
}

/// An icon on a [`Button`], in one of two kinds a handle does not tell:
/// drawn in one colour, or in its own colours.
#[derive(Clone, Debug)]
pub struct Icon {
    pub(super) handle: svg::Handle,
    pub(super) own_colors: bool,
}

impl Icon {
    /// An icon of one colour, drawn in the state's: `button.icon(state)`'s
    /// colour (`toolbar.button_icon(state)`'s on a toolbar's button) where
    /// the theme states one, else the label's in that state, at the state's
    /// opacity, in that colour's grey where the theme states
    /// `IconRenderingMode::Grayscale` for the state, as KDE does for a
    /// disabled icon; where it states `IconRenderingMode::Lightened`, in the
    /// stated colour as it is, else in the label's lightened
    /// (`icons::lightened`), as KDE does for a hovered or pressed tool
    /// button's icon. iced's `Svg::color` paints every visible pixel in it
    /// and keeps the pixel's own alpha, so the handle is one of an opaque
    /// icon: one coloured in a translucent text would be faded twice.
    #[must_use]
    pub fn in_text_color(handle: svg::Handle) -> Self {
        Self {
            handle,
            own_colors: false,
        }
    }

    /// An icon that keeps its own colours, at the state's opacity, each
    /// turned to its grey where the theme states
    /// `IconRenderingMode::Grayscale` for the state, each lightened
    /// (`icons::lightened_icon`) where it states
    /// `IconRenderingMode::Lightened`.
    #[must_use]
    pub fn in_own_colors(handle: svg::Handle) -> Self {
        Self {
            handle,
            own_colors: true,
        }
    }
}

/// Where an [`IconLeaf`] learns its paint.
enum Paint {
    /// From the button that holds it, before it draws its content.
    Button(Rc<Cell<ButtonPaint>>),
    /// The text colour its surroundings hand down.
    TextColor,
    /// Its own colours, at the opacity stated.
    OwnColors(Option<f32>),
}

/// What a button tells its icon as it draws.
#[derive(Clone, Copy, Default)]
struct ButtonPaint {
    paint: MarkPaint,
    /// Whether the icon keeps its own colours.
    own_colors: bool,
    /// Whether the button is hovered or pressed.
    over: bool,
}

/// An svg laid out `size` square, or at its own size where `None`.
struct IconLeaf {
    handle: svg::Handle,
    /// The svg drawn in its place on a hovered or pressed button.
    over: Option<svg::Handle>,
    size: Option<f32>,
    paint: Paint,
}

/// What a push button hands an operation before its focus
/// (`Operation::custom`), so that a dialog knows it from its other controls
/// ([`super::Dialog`]).
pub(crate) struct PushButton {
    /// Whether it is the button Enter presses in a dialog
    /// ([`ButtonKind::Default`]).
    pub(crate) accepts: bool,
    /// Whether it accepts the dialog it stands in: the default button, or
    /// one of the accepting role ([`native_theme::DialogButtonRole::Accept`]).
    pub(crate) accepting: bool,
    /// Whether its focus follows, a Tab stop.
    pub(crate) focusable: bool,
    /// Set by the operation to click the button, which it answers in the
    /// next frame.
    pub(crate) click: bool,
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for IconLeaf
where
    Renderer: svg::Renderer + image::Renderer<Handle = image::Handle>,
{
    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Shrink)
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let size = match self.size {
            Some(size) => Size::new(size, size),
            None => {
                let own = renderer.measure_svg(&self.handle);
                Size::new(own.width as f32, own.height as f32)
            }
        };
        layout::Node::new(limits.resolve(Length::Shrink, Length::Shrink, size))
    }

    fn draw(
        &self,
        _tree: &Tree,
        renderer: &mut Renderer,
        _theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let told = match &self.paint {
            Paint::Button(told) => told.get(),
            Paint::TextColor => ButtonPaint::default(),
            Paint::OwnColors(opacity) => ButtonPaint {
                paint: MarkPaint {
                    opacity: *opacity,
                    ..MarkPaint::default()
                },
                own_colors: true,
                over: false,
            },
        };
        let handle = (self.over.as_ref())
            .filter(|_| told.over)
            .unwrap_or(&self.handle);
        let text = (!told.own_colors).then_some(style.text_color);
        told.paint
            .draw_icon(renderer, handle, text, layout.bounds(), *viewport);
    }
}

/// An svg `size` logical pixels square, drawn in the text colour its
/// surroundings hand down: on iced's own button, the label's colour in each
/// status (`renderer::Style::text_color`, iced_widget 0.14.2
/// `src/button.rs`, `draw`), which iced's own `Svg` does not read. A
/// translucent colour's alpha is drawn as the icon's opacity, as the
/// renderers drop `Svg::color`'s alpha.
///
/// Requires the `widgets` feature (on by default) and a renderer that draws
/// svgs and images (iced's `svg` and `image` features).
pub fn text_icon<'a, Message, Renderer>(
    handle: svg::Handle,
    size: f32,
) -> Element<'a, Message, Theme, Renderer>
where
    Renderer: svg::Renderer + image::Renderer<Handle = image::Handle> + 'a,
{
    Element::new(IconLeaf {
        handle,
        over: None,
        size: Some(size),
        paint: Paint::TextColor,
    })
}

/// An svg `size` logical pixels square, or at its own size where `None`, in
/// its own colours. Under [`crate::window_scale`] it is drawn as its pixels
/// at the window's scale, each by its alpha; iced's own `Svg` lays the
/// translucent ones darker than they are on `wgpu` (iced_wgpu 0.14.0
/// `src/image/vector.rs`, `upload`).
///
/// Requires the `widgets` feature (on by default) and a renderer that draws
/// svgs and images (iced's `svg` and `image` features).
pub fn own_colors_icon<'a, Message, Renderer>(
    handle: svg::Handle,
    size: Option<f32>,
) -> Element<'a, Message, Theme, Renderer>
where
    Renderer: svg::Renderer + image::Renderer<Handle = image::Handle> + 'a,
{
    own_colors_at(handle, size, None)
}

/// [`own_colors_icon`] at `opacity`, the svg's own where `None`.
pub(crate) fn own_colors_at<'a, Message, Renderer>(
    handle: svg::Handle,
    size: Option<f32>,
    opacity: Option<f32>,
) -> Element<'a, Message, Theme, Renderer>
where
    Renderer: svg::Renderer + image::Renderer<Handle = image::Handle> + 'a,
{
    Element::new(IconLeaf {
        handle,
        over: None,
        size,
        paint: Paint::OwnColors(opacity),
    })
}

/// A push button in the theme's look, which takes the keyboard focus.
///
/// Its body and label in each status are what its kind's style function
/// gives ([`ButtonKind`]), drawn by the crate's part painter with the
/// state's shadows the theme states under the body
/// (`button.body(state).shadows`), so a Breeze button's shadow goes while
/// it is pressed, checked or disabled. It reports itself to iced's focus
/// operations, so `focus_next` and `focus_previous` reach it, takes the
/// focus at a left press or a touch on it and loses it at one elsewhere;
/// while it holds a focus that followed a key it draws the body's line for
/// `FOCUS_VISIBLE` where the theme states one, and the theme's focus ring
/// (the part's own, else `focus_ring`), which shows for a focus that
/// followed a click only where the theme's ring is not keyboard-only. Space
/// holds it pressed, drawn so, and clicks it at the key's release, as
/// `QAbstractButton` does; Escape, or the focus leaving, while it is held
/// lets it go unclicked. Enter presses it once for each press of the key.
/// Where the theme states `button.interaction` `GtkButton`, Space acts as
/// Enter does, at the key's press (gnome-rows.md GN-89.26); `WinUiButton`,
/// Enter holds it as Space does, and another key pressed meanwhile lets it
/// go and goes on; `NsButton`, a press never gives it the focus and the keys
/// are those above, as no source gives macOS'; where it states
/// none the button takes no focus and no key, as iced's. Where it states
/// `button.takes_tab` `false` the Tab key passes the button by. A button
/// without a message is disabled: no Tab stop, no focus. A toolbar's button takes the
/// focus as `toolbar.button_focus` states it: not at all (`Never`), by the
/// Tab key alone, a press leaving the focus where iced leaves it (`Tab`),
/// or by both (`TabAndClick`).
///
/// Its icon, before the label `button.icon_text_gap` from it, is drawn in
/// the state's colour and opacity ([`Icon`]), as large as `button.icon`
/// (`toolbar.button_icon`) states, else at the handle's own size. Its
/// padding is its kind's body's at rest ([`button_kind_padding`]: the
/// part's stated sides, iced's button padding where it states none), and
/// the content is at least as large as the part's `min_size` leaves inside
/// it ([`button_kind_content_min_size`]). A toolbar button that shows its
/// icon alone is `toolbar.image_button_width` wide where the theme states
/// it, the icon in its middle, no padding beside it, and wider only for an
/// icon that needs more inside its line ([`tool_button_icon_box`]). One that
/// shows its label alone keeps `toolbar.button_label_spaces` advances of its font's
/// space beside it, its label's text as wide as Qt's natural width where
/// the label is a [`super::TextLine`] or iced's `text` (K258, K257). Where
/// the theme states `toolbar.text_button_as_push_button` `true` (adwaita,
/// GN-51), a toolbar button that shows its text and no icon is drawn as a
/// [`ButtonKind::Plain`] one: `button.body`'s and `button.label`'s look,
/// padding and least size in every state; it takes the focus as the bar's
/// buttons do.
///
/// Requires the `widgets` feature (on by default) and a renderer that draws
/// svgs and images (iced's `svg` and `image` features).
pub struct Button<'a, Message, Renderer> {
    kind: ButtonKind,
    /// The label; none on a button that shows its icon alone.
    label: Option<Element<'a, Message, Theme, Renderer>>,
    icon: Option<Icon>,
    /// The icon's other form while the button is hovered or pressed.
    over_icon: Option<Icon>,
    on_press: Option<Message>,
    /// Enabled apart from the message, the crate's menu titles and rows;
    /// `None`: enabled where a message is set.
    enabled: Option<bool>,
    checked: bool,
    id: Option<widget::Id>,
    style: StyleFn<'a>,
    checked_style: StyleFn<'a>,
    /// On the heap, as the module `sizes` holds every widget's look.
    look: Box<ButtonLook>,
    padding: Padding,
    /// The room round the box it draws, inside its own: the body's margin
    /// at rest (kde-breeze's push button 1, K262; a tool button's
    /// [`tool_margin`]), none on a side the theme leaves unstated.
    margin: Padding,
    /// The part's least size, padding included, on each axis it states one.
    min: [Option<f32>; 2],
    gap: f32,
    /// An expander header's arrow, and whether it stands after the title
    /// (the label); `None` on every other button.
    arrow: Option<(Element<'a, Message, Theme, Renderer>, bool)>,
    /// The box round that arrow, where the theme states one.
    arrow_box: Option<Box<ArrowBox>>,
    /// Whether the expander whose header this is stands open.
    expanded: bool,
    /// The letter its label marks ([`Self::mnemonic`]).
    mnemonic: Option<char>,
    /// The context's direction is right to left: the content is mirrored,
    /// the icon after the label, an expander's arrow at the other end.
    rtl: bool,
    /// A toolbar button's `toolbar.button_label_spaces`, where stated, and
    /// whether its label is on whole pixels and measured as Qt's
    /// (`typography.font_whole_pixels`, `text_metrics`): the room a label
    /// shown without an icon keeps beside it ([`spaced::Spaced`]).
    label_spaces: Option<(f32, (bool, bool))>,
    /// The theme measures text as Qt does (`typography.text_metrics`
    /// `QtFontMetrics`): an icon and the label after it lie where KDE's Qt
    /// lays them ([`beside::BesideIcon`]).
    qt: bool,
    /// Whether it accepts the dialog it stands in ([`Self::accepting`]).
    accepting: bool,
    /// A tool button drawn as a push button while it shows its text alone
    /// (`toolbar.text_button_as_push_button`): its tool button's form,
    /// which an icon given it brings back ([`Self::icon`]).
    tool: Option<Box<KindForm<'a>>>,
    /// Set on a menu's title whose body has a way to go ([`Self::going`]).
    opens: Option<Opens<'a>>,
}

impl<'a, Message, Renderer> Button<'a, Message, Renderer>
where
    Message: Clone + 'a,
    Renderer: svg::Renderer + image::Renderer<Handle = image::Handle> + 'a,
{
    /// A `kind` button of the theme `r` showing `label`, a
    /// [`super::TextLine`] or any element, disabled until
    /// [`Self::on_press_maybe`] gives it a message.
    ///
    /// # Errors
    ///
    /// [`crate::Unmapped`] where the theme states the kind's style, its
    /// shadows, its focused line or its focus ring in a form iced cannot
    /// draw.
    pub fn new(
        r: &ResolvedTheme,
        kind: ButtonKind,
        label: impl Into<Element<'a, Message, Theme, Renderer>>,
    ) -> Mapped<Self> {
        Self::of_kind(r, kind, Some(label.into()), None)
    }

    /// A `kind` button of the theme `r` showing `icon` alone, as a
    /// toolbar's buttons do: its label colours reach the icon where the
    /// theme states no icon colour ([`Icon`]). It is as wide as the icon in
    /// the kind's padding: a push button's least width (`min_size`) is one's
    /// that shows text, its least height holds here too; a tool button
    /// ([`ButtonKind::Toolbar`]) is at least `toolbar.button(NONE).min_size`
    /// each way the theme states it (adwaita's 34 x 34), and
    /// `toolbar.image_button_width` wide where that is stated, whatever its
    /// padding (macos-rows.md MAC-60.59).
    ///
    /// # Errors
    ///
    /// As [`Self::new`], and for a tool button where the theme states
    /// `toolbar.image_button_width` as no length.
    pub fn icon_only(r: &ResolvedTheme, kind: ButtonKind, icon: Icon) -> Mapped<Self> {
        Self::of_kind(r, kind, None, Some(icon))
    }

    fn of_kind(
        r: &ResolvedTheme,
        kind: ButtonKind,
        label: Option<Element<'a, Message, Theme, Renderer>>,
        icon: Option<Icon>,
    ) -> Mapped<Self> {
        // A tool button that shows its text alone, drawn as a push button
        // where `toolbar.text_button_as_push_button` states it (adwaita,
        // GN-51); its tool form kept for an icon given later.
        let pushed = kind == ButtonKind::Toolbar
            && label.is_some()
            && icon.is_none()
            && r.toolbar.text_button_as_push_button == Some(true);
        let drawn = if pushed { ButtonKind::Plain } else { kind };
        let tool = if pushed {
            Some(Box::new(KindForm::of(r, kind, true)?))
        } else {
            None
        };
        // Breeze's tool button takes its text's own height, its push button,
        // a flat one too, the even box (`Style::pushButtonSizeFromContents`).
        let label = match r.button.even_label_box {
            Some(true) if drawn != ButtonKind::Toolbar => {
                label.map(|label| Element::new(EvenBox(label)))
            }
            _ => label,
        };
        let mut form = KindForm::of(r, drawn, label.is_some())?;
        if let Some(tool) = &tool {
            form.look.takes_focus = tool.look.takes_focus;
            form.look.tool_focus = tool.look.tool_focus;
        }
        let KindForm {
            style,
            checked_style,
            look,
            padding,
            margin,
            min,
            label_spaces,
        } = form;
        Ok(Self {
            kind,
            label,
            icon,
            over_icon: None,
            on_press: None,
            enabled: None,
            checked: false,
            id: None,
            style,
            checked_style,
            look,
            padding,
            margin,
            min,
            gap: r.button.icon_text_gap,
            arrow: None,
            arrow_box: None,
            expanded: false,
            rtl: r.context.direction == native_theme::Direction::Rtl,
            label_spaces,
            mnemonic: None,
            qt: super::drop_down::bounding::qt_metrics(r),
            accepting: false,
            tool,
            opens: None,
        })
    }
}

/// What a button of a kind is drawn by: its styles, its look, its padding,
/// its margin, its least size and a tool button's room beside its label.
struct KindForm<'a> {
    style: StyleFn<'a>,
    checked_style: StyleFn<'a>,
    look: Box<ButtonLook>,
    padding: Padding,
    margin: Padding,
    min: [Option<f32>; 2],
    label_spaces: Option<(f32, (bool, bool))>,
}

impl<'a> KindForm<'a> {
    /// The form of a `kind` button of `r`, one that shows a label where
    /// `labelled`.
    fn of(r: &ResolvedTheme, kind: ButtonKind, labelled: bool) -> Mapped<Self> {
        fn boxed<'a>(style: Mapped<impl Fn(&Theme, Status) -> Style + 'a>) -> Mapped<StyleFn<'a>> {
            style.map(|style| Box::new(style) as StyleFn<'a>)
        }
        // The line a tool button's text gives it takes no room: its padding
        // and its sizes are `toolbar.button`'s.
        let line = (r.toolbar.text_button_stroke.as_ref())
            .filter(|_| kind == ButtonKind::Toolbar && labelled);
        let (style, checked_style) = match kind {
            ButtonKind::Plain => (
                boxed(crate::styles::button(r))?,
                boxed(crate::styles::button_toggle(r, true))?,
            ),
            ButtonKind::Flat => (
                boxed(crate::styles::button_flat(r, false))?,
                boxed(crate::styles::button_flat(r, true))?,
            ),
            ButtonKind::Toolbar => {
                let rest = kind.source().body(r, WidgetState::NONE, WidgetState::NONE);
                let rest = titled::lined(rest, line);
                (
                    boxed(crate::styles::toolbar_button_outlined(r, false, &rest))?,
                    boxed(crate::styles::toolbar_button_outlined(r, true, &rest))?,
                )
            }
            ButtonKind::Primary => (
                boxed(crate::styles::button_primary(r))?,
                boxed(crate::styles::button_primary(r))?,
            ),
            ButtonKind::Default => (
                boxed(crate::styles::button_default(r))?,
                boxed(crate::styles::button_default(r))?,
            ),
            ButtonKind::Danger => (
                boxed(crate::styles::button_danger(r))?,
                boxed(crate::styles::button_danger(r))?,
            ),
            ButtonKind::Success => (
                boxed(crate::styles::button_success(r))?,
                boxed(crate::styles::button_success(r))?,
            ),
            ButtonKind::Warning => (
                boxed(crate::styles::button_warning(r))?,
                boxed(crate::styles::button_warning(r))?,
            ),
            ButtonKind::Link => (
                boxed(crate::styles::button_link(r))?,
                boxed(crate::styles::button_link(r))?,
            ),
        };
        let look = Box::new(lined_look(r, kind, line)?);
        // Breeze gives a push button a least width only where it has text
        // (`Style::pushButtonSizeFromContents`, Breeze 6.8.4); a tool button
        // keeps both axes, as GTK's toolbar image button is 34 x 34 round
        // its 16 px icon (adwaita, GN-51, GN-13), and round an icon alone
        // the width macOS gives it.
        let (padding, min) = if kind == ButtonKind::Toolbar && !labelled {
            icon_form(r)?
        } else {
            let (_, rest) = button_kind_body(r, kind);
            let [width, height] = rest.min_size;
            let least = width.filter(|_| labelled);
            (button_kind_padding(r, kind), [least, height])
        };
        let margin = button_margin(r, kind)?;
        // Qt's tool button keeps two spaces beside its text (K258).
        let label_spaces = match (kind, r.toolbar.button_label_spaces) {
            (ButtonKind::Toolbar, Some(spaces)) if spaces.is_finite() && spaces >= 0.0 => {
                use super::drop_down::bounding;
                Some((spaces, (bounding::whole_pixels(r), bounding::qt_metrics(r))))
            }
            (ButtonKind::Toolbar, Some(_)) => {
                return Err(crate::Unmapped("toolbar.button_label_spaces"));
            }
            _ => None,
        };
        Ok(Self {
            style,
            checked_style,
            look,
            padding,
            margin,
            min,
            label_spaces,
        })
    }
}

impl<'a, Message, Renderer> Button<'a, Message, Renderer>
where
    Message: Clone + 'a,
    Renderer: svg::Renderer + image::Renderer<Handle = image::Handle> + 'a,
{
    /// A `kind` button of the theme `r` showing `label` centred, whose
    /// marked letter takes Alt and it across the window under a
    /// [`super::window_scale`], as `native_theme::fonts::mnemonic_in_window`
    /// has it: the button is clicked and the focus stays where it was, or,
    /// where controls share the letter, it takes the focus alone on its turn
    /// (kde-more.md K616, K621, K622, K644). Disabled until
    /// [`Self::on_press_maybe`] gives it a message.
    ///
    /// # Errors
    ///
    /// As [`Self::new`].
    pub fn mnemonic(r: &ResolvedTheme, kind: ButtonKind, label: MnemonicLine) -> Mapped<Self>
    where
        Renderer: iced_core::text::Renderer<Font = iced_core::Font>,
    {
        let key = label.key();
        Ok(Self {
            mnemonic: key,
            ..Self::new(r, kind, label.centred())?
        })
    }

    /// A button drawn by `style` alone, `padding` round `label`, that takes
    /// no focus and looks enabled where `enabled`, with a message or
    /// without: a menu's title or row, none of which takes the focus.
    pub(crate) fn of_style(
        style: impl Fn(&Theme, Status) -> Style + Clone + 'a,
        padding: Padding,
        label: impl Into<Element<'a, Message, Theme, Renderer>>,
        enabled: bool,
    ) -> Self {
        Self {
            kind: ButtonKind::Plain,
            label: Some(label.into()),
            icon: None,
            over_icon: None,
            on_press: None,
            enabled: Some(enabled),
            checked: false,
            id: None,
            style: Box::new(style.clone()),
            checked_style: Box::new(style),
            look: Box::new(ButtonLook::bare()),
            padding,
            margin: Padding::ZERO,
            min: [None, None],
            gap: 0.0,
            arrow: None,
            arrow_box: None,
            expanded: false,
            rtl: false,
            label_spaces: None,
            mnemonic: None,
            qt: false,
            accepting: false,
            tool: None,
            opens: None,
        }
    }

    /// This button of [`Self::of_style`], a menu's title, its body going by
    /// `moves` from one of the looks `opens` gives to the next, each with the
    /// menu open or not.
    #[cfg_attr(not(feature = "iced_aw"), allow(dead_code))]
    pub(crate) fn going(mut self, moves: PartMoves, opens: Opens<'a>) -> Self {
        self.look.moves = Some(moves);
        self.opens = Some(opens);
        self
    }

    /// The header of the platform's own expander, drawn by `style` (the
    /// header's, [`crate::styles::expander`]): `arrow` and `title` in one
    /// row as wide and high as the header's room, `gap` apart and centred
    /// on each other, the arrow after the title where `expander.arrow_side`
    /// is `Trailing` (at the row's far end), else before it. A Tab stop
    /// that Space and Enter press at the key's press, and that a press of
    /// the pointer presses at once without giving it the focus, as KDE's
    /// expander header (kde-more.md K928). Where the theme does not state
    /// `button.interaction` `QAbstractButton` it is drawn pressed until the
    /// release. While it holds the focus it
    /// shows `expander.header(FOCUSED)`'s focus indicator where the theme
    /// states one, else the theme's `focus_ring`: a `Ring` round the
    /// header; an `Underline` under the title's box, its edges on whole
    /// device pixels, drawn only inside the expander, which ends at the
    /// header while it is closed ([`Self::expanded`]; spec §2.6,
    /// `ExpanderWidget::header` focus; K201). Its padding is
    /// `expander.header(NONE)`'s stated sides, iced's button padding on the
    /// others; disabled until [`Self::on_press_maybe`] gives it a message.
    /// While it is pressed, a [`super::expander_arrow`] is in
    /// `expander.arrow(PRESSED)`'s colour, where a rule states one.
    /// Where the theme states `expander.arrow_button`'s size, `arrow` stands
    /// in the middle of that box, drawn in the header's state, its margin
    /// on the arrow's side in place of the padding there. The header and that
    /// box go from one state's look to the next's each by the fades its part
    /// states, else by its transition.
    ///
    /// # Errors
    ///
    /// [`crate::Unmapped`] where the theme states the focus indicator or the
    /// box round the arrow in a form iced cannot draw.
    pub fn expander_header(
        r: &ResolvedTheme,
        style: impl Fn(&Theme, Status) -> Style + Clone + 'a,
        arrow: impl Into<Element<'a, Message, Theme, Renderer>>,
        title: impl Into<Element<'a, Message, Theme, Renderer>>,
        gap: f32,
    ) -> Mapped<Self> {
        use native_theme::FocusKind;

        let homes = crate::RingHomes::EXPANDER_HEADER;
        let focused = r.expander.header(WidgetState::FOCUSED);
        let underlined = crate::part_focus(r, &focused, homes)
            .is_some_and(|(f, _)| f.kind == FocusKind::Underline);
        let (rings, underline) = if underlined {
            let underline = match crate::part_focus(r, &focused, homes) {
                Some((f, homes)) => crate::mapping::underline_look(r, f, &homes)?,
                None => None,
            };
            ((None, None), underline)
        } else {
            let ring =
                |flags: WidgetState| part_ring_look(r, &r.expander.header(flags), homes, 0.0);
            (
                (
                    ring(WidgetState::FOCUSED)?,
                    ring(WidgetState::FOCUS_VISIBLE)?,
                ),
                None,
            )
        };
        let mut button = Self::of_style(
            style,
            crate::padding_with(
                &r.expander.header(WidgetState::NONE),
                0.0,
                iced_widget::button::DEFAULT_PADDING,
            ),
            title,
            true,
        );
        button.enabled = None;
        let off = WidgetState::DISABLED;
        button.look.arrow_off = [WidgetState::NONE, WidgetState::OPEN].map(|open| {
            let dim = Dim::of(
                r,
                off,
                |state| r.expander.header_label(state),
                |state| r.expander.arrow(state | open),
            );
            let arrow = MarkPaint::of(&r.expander.arrow(off | open));
            arrow.color.map(|color| dim.icon(arrow, Some(color)))
        });
        button.look.arrow_pressed = [WidgetState::NONE, WidgetState::OPEN].map(|open| {
            let held = WidgetState::PRESSED;
            let arrow = (r.expander).arrow(StyleQuery::new(held | open).asking(held));
            (arrow.from_state.contains(IconStated::COLOR)).then(|| MarkPaint::of(&arrow))
        });
        button.look.rings = rings;
        button.look.underline = underline;
        button.look.takes_focus = true;
        button.look.acts_at_press = true;
        button.look.moves = header_moves(r);
        button.look.answers = ButtonAnswers::of_header(r);
        button.gap = gap;
        button.rtl = r.context.direction == native_theme::Direction::Rtl;
        button.arrow = Some((
            arrow.into(),
            r.expander.arrow_side == Some(native_theme::ArrowSide::Trailing),
        ));
        button.arrow_box = ArrowBox::of(r)?.map(Box::new);
        Ok(button)
    }

    /// Whether the expander whose header this is stands open, its box going
    /// on below the header; else it ends at the header's lower edge, which
    /// clips the focus's underline. Disabled or pressed, its arrow is
    /// `expander.arrow(OPEN)`'s while it is open. Closed where unset.
    #[must_use]
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = expanded;
        self
    }

    /// The icon before the label. A toolbar button drawn as a push button
    /// while it showed its text alone (`toolbar.text_button_as_push_button`)
    /// is a tool button again, its padding the tool button's: give the icon
    /// before [`Self::padding`].
    #[must_use]
    pub fn icon(mut self, icon: Icon) -> Self {
        if let Some(tool) = self.tool.take() {
            let KindForm {
                style,
                checked_style,
                look,
                padding,
                margin,
                min,
                label_spaces,
            } = *tool;
            self.style = style;
            self.checked_style = checked_style;
            self.look = look;
            self.padding = padding;
            self.margin = margin;
            self.min = min;
            self.label_spaces = label_spaces;
        }
        self.icon = Some(icon);
        self
    }

    /// The icon drawn in place of [`Self::icon`]'s while the button is
    /// hovered or pressed, laid out at the size of that one.
    #[must_use]
    pub(super) fn over_icon(mut self, icon: Option<Icon>) -> Self {
        self.over_icon = icon;
        self
    }

    /// The button as a Tab stop whatever its kind: a toolbar's that stands
    /// in no toolbar.
    #[must_use]
    pub(super) fn tab_stop(mut self) -> Self {
        self.look.takes_focus = true;
        self.look.tool_focus = None;
        self
    }

    /// The button as one that accepts the dialog it stands in, as a
    /// [`native_theme::DialogButtonRole::Accept`] one does: a Kirigami dialog
    /// opened again gives it the focus that was on a footer button
    /// ([`super::Dialog`]). The default button accepts whatever this says.
    #[must_use]
    pub(super) fn accepting(mut self, accepting: bool) -> Self {
        self.accepting = accepting;
        self
    }

    /// The message a press sends; `None` disables the button.
    #[must_use]
    pub fn on_press_maybe(mut self, message: Option<Message>) -> Self {
        self.on_press = message;
        self
    }

    /// Whether the button is on, a toggle's state. `Plain`, `Flat` and
    /// `Toolbar` have a look of their own for it, whose style functions
    /// take it; another kind keeps its fill, line and label, and its part
    /// is still asked with `CHECKED` for the shadow, the focused line and
    /// the icon.
    #[must_use]
    pub fn checked(mut self, on: bool) -> Self {
        self.checked = on;
        self
    }

    /// The button's id, by which iced's focus operations find it.
    #[must_use]
    pub fn id(mut self, id: impl Into<widget::Id>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// The padding round the content, in place of the kind's, as iced's
    /// `Button::padding`; the button stays at least the part's least size.
    #[must_use]
    pub fn padding(mut self, padding: impl Into<Padding>) -> Self {
        self.padding = padding.into();
        self
    }
}

/// `content` at least as large as the least size `min` leaves inside
/// `padding` on each axis the theme states one, centred:
/// [`crate::at_least_axes`] on the stated axes alone, the content the first
/// child at each level, so that the first child's first child is it.
fn floored<'a, Message, Renderer>(
    content: Element<'a, Message, Theme, Renderer>,
    [width, height]: [Option<f32>; 2],
    padding: Padding,
) -> Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    let width = width.map(|w| (w - padding.left - padding.right).max(0.0));
    let height = height.map(|h| (h - padding.top - padding.bottom).max(0.0));
    let content = match height {
        Some(height) => iced_widget::Row::new()
            .push(content)
            .push(iced_widget::Space::new().height(height))
            .align_y(iced_core::alignment::Vertical::Center)
            .into(),
        None => content,
    };
    match width {
        Some(width) => iced_widget::Column::new()
            .push(content)
            .push(iced_widget::Space::new().width(width))
            .align_x(iced_core::alignment::Horizontal::Center)
            .into(),
        None => content,
    }
}

/// The widget a [`Button`] becomes: its settings, and its content, the
/// icon and the label, laid out at least the least content size.
struct ButtonWidget<'a, Message, Renderer> {
    content: Element<'a, Message, Theme, Renderer>,
    on_press: Option<Message>,
    enabled: bool,
    checked: bool,
    id: Option<widget::Id>,
    style: StyleFn<'a>,
    look: ButtonLook,
    padding: Padding,
    /// The room round the box it draws, inside its bounds, which take the
    /// pointer: Qt's tool button is hovered over its whole widget box.
    margin: Padding,
    /// Whether it is drawn by `toolbar.button`, which is a circle where the
    /// box is square and its corners reach half its side
    /// ([`Look::circle_in`]).
    circle: bool,
    /// What the icon draws by, set before the content draws.
    icon: Rc<Cell<ButtonPaint>>,
    /// Whether the icon keeps its own colours, at rest and hovered or
    /// pressed.
    own_colors: [bool; 2],
    /// Whether Enter presses it in a dialog.
    accepts: bool,
    /// Whether it accepts the dialog it stands in.
    accepting: bool,
    /// An expander header's title: its index in the content's row.
    title: Option<usize>,
    /// The box round an expander header's arrow, and the arrow's index in
    /// the content's row.
    arrow_box: Option<(Box<ArrowBox>, usize)>,
    /// Whether the expander whose header this is stands open.
    expanded: bool,
    /// The letter its label marks ([`Button::mnemonic`]).
    mnemonic: Option<char>,
    /// A push button's label alone, centred across the box inside its
    /// padding as Qt centres it ([`super::text_line::with_centring`]), or
    /// a label after an icon laid in that box as Qt lays the two
    /// ([`beside::BesideIcon`]).
    centres_label: bool,
    /// [`Button::opens`].
    opens: Option<Opens<'a>>,
}

/// The button's own state: pressed, its focus, and the status at the last
/// redraw request, which iced's button keeps on the widget.
struct State {
    pressed: bool,
    /// A key that holds it ([`ButtonWidget::is_held_by`]) went down while it
    /// was focused and is not yet released.
    key_held: bool,
    /// Clicked by an operation ([`PushButton::click`]), to be answered.
    clicked: bool,
    /// What Alt and the label's letter does to it, marked by the window
    /// (`super::mnemonic::dispatch`) and taken on the same key press.
    mnemonic: Option<MnemonicEffect>,
    focus: Focus,
    status: Option<Status>,
    /// The body's way to its state's look, and that of the box round an
    /// expander header's arrow.
    fade: PartFade,
    arrow_fade: PartFade,
}

/// The body of a button drawn by `style` with `look`, checked where
/// `checked`, at `state`: the style function's fill and line in its
/// status, the line for `FOCUS_VISIBLE` in their place, the status's
/// shadows; the fill ending under an opaque line where the part's line
/// lies at the state (the focused line's own while it shows), as
/// [`crate::widgets::part_box`] draws the part.
fn body_look(
    style: &StyleFn<'_>,
    look: &ButtonLook,
    checked: bool,
    theme: &Theme,
    state: WidgetState,
) -> Look {
    let status = status_of(state);
    let drawn = style(theme, status);
    let [unchecked_dim, checked_dim] = look.body_dim;
    let opacity = match status {
        Status::Disabled if checked => checked_dim,
        Status::Disabled => unchecked_dim,
        _ => 1.0,
    };
    let look = look.state(checked, status);
    let mut border = drawn.border;
    let mut align = look.map_or(LineAlign::Inside, |look| look.align);
    let focus_line = (look.and_then(|look| look.focus_line))
        .filter(|_| state.contains(WidgetState::FOCUS_VISIBLE));
    if let Some((line, width)) = focus_line {
        border.color = line.over(painted(drawn.background));
        border.width = line.width(width);
        align = line.align;
    }
    let shadows = look.map_or_else(|| Arc::from([]), |look| Arc::clone(&look.shadows));
    let fill = painted(drawn.background);
    let body = Look::of_style(drawn.background, border, shadows, align)
        .with_inset(look.and_then(|look| look.inset))
        .at_opacity(opacity);
    let body = match look {
        Some(look) => body.with_form(&look.form, fill),
        None => body,
    };
    match focus_line {
        Some((line, width)) => body.with_line_over_ramp(line, width),
        None => body,
    }
}

/// The status iced's button is drawn in for a body at `state`.
fn status_of(state: WidgetState) -> Status {
    if state.contains(WidgetState::DISABLED) {
        Status::Disabled
    } else if state.contains(WidgetState::PRESSED) {
        Status::Pressed
    } else if state.contains(WidgetState::HOVER) {
        Status::Hovered
    } else {
        Status::Active
    }
}

impl<Message, Renderer> ButtonWidget<'_, Message, Renderer> {
    /// The body's state in `status` with `focus`: `FOCUS_VISIBLE` while the
    /// focus followed a key, as its line shows; of a menu's title with a way
    /// to go whose menu is open `OPEN` alone, as it is drawn then.
    fn flags(&self, status: Status, focus: Focus) -> WidgetState {
        let state = match status {
            Status::Disabled => return WidgetState::DISABLED,
            _ if (self.opens.as_ref()).is_some_and(|opens| (opens.is)()) => {
                return WidgetState::OPEN;
            }
            Status::Active => WidgetState::NONE,
            Status::Hovered => WidgetState::HOVER,
            Status::Pressed => WidgetState::PRESSED,
        };
        if focus.field && self.focusable() && focus.window && focus.by_key {
            state | WidgetState::FOCUSED | WidgetState::FOCUS_VISIBLE
        } else {
            state
        }
    }

    /// The body at `state` ([`body_look`]).
    fn body(&self, theme: &Theme, state: WidgetState) -> Look {
        match &self.opens {
            Some(opens) if !state.contains(WidgetState::DISABLED) => {
                let open = state.contains(WidgetState::OPEN);
                let style: StyleFn<'_> =
                    Box::new(move |theme, status| (opens.style)(theme, status, open));
                body_look(&style, &self.look, self.checked, theme, state)
            }
            _ => body_look(&self.style, &self.look, self.checked, theme, state),
        }
    }

    /// Whether the button can hold the focus: enabled, of a kind that takes
    /// it, and where the theme states a `button.interaction` or, for a
    /// toolbar's button, `toolbar.button_focus`; iced 0.14's own `button`
    /// takes none (iced_widget 0.14.2 `src/button.rs`, `operate`, reports no
    /// focusable).
    fn focusable(&self) -> bool {
        let look = &self.look;
        self.enabled
            && look.takes_focus
            && (look.answers.holds_focus() || look.tool_focus.is_some())
    }

    /// Whether the Tab key reaches it: a toolbar's button as
    /// `toolbar.button_focus` states, any other as `button.takes_tab` does.
    fn is_tab_stop(&self) -> bool {
        self.focusable() && (self.look.tool_focus.is_some() || self.look.answers.is_tab_stop())
    }

    /// Whether a left press gives it the focus.
    fn press_focuses(&self) -> bool {
        self.focusable()
            && !self.look.acts_at_press
            && match self.look.tool_focus {
                Some(focus) => focus != ToolbarButtonFocus::Tab,
                None => self.look.answers.press_focuses(),
            }
    }

    /// Whether the press of `named` holds the focused button down until its
    /// release: Space, but where a rule has it act at the press, and Enter
    /// under WinUI's.
    fn is_held_by(&self, named: keyboard::key::Named) -> bool {
        use keyboard::key::Named;
        self.look.space_at_release
            && match self.look.answers.rule {
                AnswerRule::Gtk => false,
                AnswerRule::WinUi => matches!(named, Named::Space | Named::Enter),
                _ => named == Named::Space,
            }
    }

    fn status(&self, state: &State, bounds: Rectangle, cursor: mouse::Cursor) -> Status {
        if !self.enabled {
            Status::Disabled
        } else if state.key_held {
            Status::Pressed
        } else if cursor.is_over(bounds) {
            if state.pressed {
                Status::Pressed
            } else {
                Status::Hovered
            }
        } else {
            Status::Active
        }
    }
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for ButtonWidget<'_, Message, Renderer>
where
    Message: Clone,
    Renderer: svg::Renderer + image::Renderer<Handle = image::Handle>,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            pressed: false,
            key_held: false,
            clicked: false,
            mnemonic: None,
            focus: Focus::default(),
            status: None,
            fade: PartFade::default(),
            arrow_fade: PartFade::default(),
        })
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    /// An expander's header fills its room, the expander's own box while
    /// it is closed; every other button its content's.
    fn size(&self) -> Size<Length> {
        let length = if self.title.is_some() {
            Length::Fill
        } else {
            Length::Shrink
        };
        Size::new(length, length)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let Some(child) = tree.children.first_mut() else {
            return layout::Node::new(Size::ZERO);
        };
        let size = self.size();
        let (padding, margin) = (self.padding, self.margin);
        let room = Padding {
            top: padding.top + margin.top,
            right: padding.right + margin.right,
            bottom: padding.bottom + margin.bottom,
            left: padding.left + margin.left,
        };
        // Given a least size, as a dialog's row gives its buttons, the
        // content keeps its own and stands in the middle of it.
        layout::positioned(
            limits,
            size.width,
            size.height,
            room,
            |limits| (self.content.as_widget_mut()).layout(child, renderer, &limits.loose()),
            |content, room| {
                let own = content.size();
                let middle = |room: f32, own: f32| ((room - own) / 2.0).max(0.0);
                content.translate(Vector::new(
                    middle(room.width, own.width),
                    middle(room.height, own.height),
                ))
            },
        )
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let bounds = layout.bounds();
        if let Some(mark) = self.mnemonic {
            let control =
                MnemonicControl::new(Some(mark), self.enabled, true, MnemonicControlKind::Button);
            let mut spot = Spot::new(control, self.is_tab_stop(), owner(tree, 0));
            operation.custom(self.id.as_ref(), bounds, &mut spot);
            if spot.set
                && let Some(state) = state_mut::<State>(tree)
            {
                state.mnemonic = spot.effect;
            }
        }
        if self.enabled
            && self.look.takes_focus
            && let Some(state) = state_mut::<State>(tree)
        {
            let focusable = self.is_tab_stop();
            let mut button = PushButton {
                accepts: self.accepts,
                accepting: self.accepting,
                focusable,
                click: false,
            };
            operation.custom(self.id.as_ref(), bounds, &mut button);
            state.clicked |= button.click;
            if focusable || state.focus.field {
                operation.focusable(self.id.as_ref(), bounds, &mut state.focus);
            }
        } else if !self.enabled && self.look.takes_focus {
            operation.custom(self.id.as_ref(), bounds, &mut Disabled(self.id.clone()));
        }
        operation.container(self.id.as_ref(), bounds);
        let (Some(child), Some(content)) = (tree.children.first_mut(), layout.children().next())
        else {
            return;
        };
        operation.traverse(&mut |operation| {
            self.content
                .as_widget_mut()
                .operate(child, content, renderer, operation);
        });
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let (focusable, press_focuses) = (self.focusable(), self.press_focuses());
        let answers = self.look.answers;
        let before = match state_mut::<State>(tree) {
            Some(state) => {
                let before = state.focus;
                state.focus.see(event, &self.look.stays(), shell);
                // Alt and the label's letter, as the window marked it:
                // clicked, the focus kept, or focused on its turn (K616,
                // K621).
                if let Event::Keyboard(keyboard::Event::KeyPressed { .. }) = event
                    && let Some(effect) = state.mnemonic.take()
                {
                    if publishes(effect)
                        && let Some(message) = self.on_press.as_ref().filter(|_| self.enabled)
                    {
                        shell.publish(message.clone());
                    }
                    if state.focus.field {
                        state.focus.by_key = true;
                    }
                    shell.capture_event();
                    shell.request_redraw();
                    return;
                }
                match event {
                    Event::Window(window::Event::Focused) => state.focus.window = true,
                    Event::Window(window::Event::Unfocused) => state.focus.window = false,
                    _ => {}
                }
                if !focusable {
                    state.focus.unfocus();
                    state.pressed &= self.enabled;
                    state.key_held = false;
                }
                before
            }
            None => return,
        };
        if let (Some(child), Some(content)) = (tree.children.first_mut(), layout.children().next())
        {
            self.content.as_widget_mut().update(
                child, event, content, cursor, renderer, clipboard, shell, viewport,
            );
        }
        let Some(state) = state_mut::<State>(tree) else {
            return;
        };
        // A press elsewhere takes the focus even where a widget before this
        // one captured it, as iced's text input lets it go: iced's `Column`
        // hands every child each event.
        if let Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
        | Event::Touch(touch::Event::FingerPressed { .. }) = event
            && !cursor.is_over(bounds)
        {
            state.focus.unfocus();
        }
        // Where the theme states no `button.interaction`, iced's own
        // `button`'s: the left button alone, no key, no focus at a press
        // but where `toolbar.button_focus` gives a toolbar's button the
        // focus, and with it the keys.
        if !shell.is_event_captured() {
            match event {
                // KDE's expander header toggles at a press of any button
                // (kde-more.md K928).
                Event::Mouse(mouse::Event::ButtonPressed(_))
                    if answers.rule == AnswerRule::Qt
                        && self.look.acts_at_press
                        && cursor.is_over(bounds) =>
                {
                    if let Some(message) = self.on_press.as_ref().filter(|_| self.enabled) {
                        shell.publish(message.clone());
                        shell.capture_event();
                    }
                }
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
                | Event::Touch(touch::Event::FingerPressed { .. }) => {
                    if cursor.is_over(bounds) {
                        if press_focuses {
                            state.focus.focus();
                        }
                        if let Some(message) = self.on_press.as_ref().filter(|_| self.enabled) {
                            if self.look.acts_at_press {
                                shell.publish(message.clone());
                            }
                            state.pressed = true;
                            shell.capture_event();
                        }
                    }
                }
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
                | Event::Touch(touch::Event::FingerLifted { .. }) => {
                    if std::mem::take(&mut state.pressed) && !self.look.acts_at_press {
                        if cursor.is_over(bounds)
                            && let Some(message) = &self.on_press
                        {
                            shell.publish(message.clone());
                        }
                        shell.capture_event();
                    }
                }
                Event::Touch(touch::Event::FingerLost { .. }) => state.pressed = false,
                Event::Keyboard(keyboard::Event::KeyPressed {
                    key: keyboard::Key::Named(named),
                    repeat,
                    ..
                }) if focusable && state.focus.field && self.is_held_by(*named) => {
                    // The other of WinUI's two keys is another key.
                    if !repeat && self.on_press.is_some() {
                        state.key_held = !(state.key_held && answers.another_key_drops());
                    }
                    shell.capture_event();
                }
                Event::Keyboard(keyboard::Event::KeyReleased {
                    key: keyboard::Key::Named(named),
                    ..
                }) if state.key_held && self.is_held_by(*named) => {
                    state.key_held = false;
                    if state.focus.field
                        && let Some(message) = &self.on_press
                    {
                        shell.publish(message.clone());
                    }
                    shell.capture_event();
                }
                Event::Keyboard(keyboard::Event::KeyPressed { .. })
                    if state.key_held && answers.another_key_drops() =>
                {
                    state.key_held = false;
                }
                // Escape while Space holds the button pressed lets it go
                // without clicking it, as `QAbstractButton` does.
                Event::Keyboard(keyboard::Event::KeyPressed {
                    key: keyboard::Key::Named(keyboard::key::Named::Escape),
                    ..
                }) if state.key_held => {
                    state.key_held = false;
                    shell.capture_event();
                }
                // KDE's expander header, and every button of GTK's.
                Event::Keyboard(keyboard::Event::KeyPressed {
                    key:
                        keyboard::Key::Named(keyboard::key::Named::Space | keyboard::key::Named::Enter),
                    repeat,
                    ..
                }) if focusable && state.focus.field => {
                    if !repeat && let Some(message) = &self.on_press {
                        shell.publish(message.clone());
                    }
                    shell.capture_event();
                }
                _ => {}
            }
        }
        // A button Space holds pressed that loses the focus, or whose
        // window loses it, is let go without being clicked.
        if state.key_held && !(state.focus.field && state.focus.window) {
            state.key_held = false;
        }
        let status = self.status(state, bounds, cursor);
        state.focus.come_and_go(event, &self.look.stays(), shell);
        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            state.status = Some(status);
            if std::mem::take(&mut state.clicked)
                && self.enabled
                && let Some(message) = &self.on_press
            {
                shell.publish(message.clone());
            }
            let flags = self.flags(status, state.focus);
            let around = (self.arrow_box.as_ref()).and_then(|(around, _)| around.moves.as_ref());
            let arrow = state.arrow_fade.frame(around, flags, *now);
            if state.fade.frame(self.look.moves.as_ref(), flags, *now) || arrow {
                shell.request_redraw();
                if let Some(opens) = &self.opens {
                    (opens.moves_on)();
                }
            }
        } else if state.status.is_some_and(|last| last != status) || state.focus != before {
            shell.request_redraw();
        }
    }

    /// The body through the part painter: the style function's fill and
    /// line in the status, the line for `FOCUS_VISIBLE` while the focus
    /// followed a key, both on their way there by the body's fades or its
    /// transition, the state's shadows under it; then the content, its
    /// text in the style's label colour and the icon in the state's paint;
    /// then the focus ring over all of it, round the drawn corners.
    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let Some(state) = state_of::<State>(tree) else {
            return;
        };
        let status = state.status.unwrap_or(Status::Disabled);
        let style = (self.style)(theme, status);
        let Some(look) = self.look.state(self.checked, status) else {
            return;
        };
        let focus = Focus {
            field: state.focus.field && self.focusable(),
            ..state.focus
        };
        let bounds = layout.bounds().shrink(self.margin);
        let flags = self.flags(status, focus);
        let body = (state.fade)
            .look(self.look.moves.as_ref(), flags, |flags| {
                self.body(theme, flags)
            })
            .unwrap_or_else(|| self.body(theme, flags));
        let body = if self.circle {
            body.circle_in(bounds.size())
        } else {
            body
        };
        crate::scale::with_widget(layout.bounds(), || paint_part(renderer, bounds, &body));
        let over = matches!(status, Status::Hovered | Status::Pressed);
        let [at_rest, when_over] = self.own_colors;
        let own_colors = if over { when_over } else { at_rest };
        let text = (!own_colors).then(|| ink(style.text_color));
        self.icon.set(ButtonPaint {
            paint: match status {
                Status::Disabled => self.look.icon_dim.icon(look.icon, text),
                _ => look.icon,
            },
            own_colors,
            over,
        });
        if let (Some(child), Some(content)) = (tree.children.first(), layout.children().next()) {
            if let Some((around, at)) = &self.arrow_box
                && let Some(arrow) = content.children().nth(*at)
            {
                around.paint(renderer, arrow.bounds(), flags, &state.arrow_fade);
            }
            let draw = |renderer: &mut Renderer| {
                self.content.as_widget().draw(
                    child,
                    renderer,
                    theme,
                    &renderer::Style {
                        text_color: ink(style.text_color),
                    },
                    content,
                    cursor,
                    viewport,
                );
            };
            let room = layout.bounds().shrink(self.margin).shrink(self.padding);
            let draw = |renderer: &mut Renderer| {
                if self.centres_label {
                    super::text_line::with_centring(room, || draw(renderer));
                } else {
                    draw(renderer);
                }
            };
            let [closed, open] = match status {
                Status::Disabled => self.look.arrow_off,
                Status::Pressed => self.look.arrow_pressed,
                Status::Active | Status::Hovered => [None; 2],
            };
            let arrow = if self.expanded { open } else { closed };
            super::mark::with_expander_arrow(arrow, || {
                // A marked label's line is cut at the button's rect (K708).
                if self.mnemonic.is_some() {
                    super::marked::with_push_button(layout.bounds(), || draw(renderer));
                } else {
                    draw(renderer);
                }
            });
        }
        let radius = style.border.radius.top_left;
        let rounded = |ring: Option<RingLook>| ring.map(|ring| RingLook { radius, ..ring });
        if let Some(ring) = focus.shown(rounded(self.look.rings.0), rounded(self.look.rings.1)) {
            for (quad, background) in [ring.quad(bounds), ring.inner_quad(bounds)]
                .into_iter()
                .flatten()
            {
                renderer.fill_quad(quad, background);
            }
        }
        if let Some(line) = focus.underlined([self.look.underline; 2])
            && let Some(title) = self
                .title
                .and_then(|i| layout.children().next()?.children().nth(i))
        {
            let clip = if self.expanded {
                let bottom = (viewport.y + viewport.height).max(bounds.y + bounds.height);
                Rectangle {
                    height: bottom - bounds.y,
                    ..bounds
                }
            } else {
                bounds
            };
            if let Some((quad, background)) =
                line.quad(text_box(title.bounds()), clip, crate::scale::current())
            {
                renderer.fill_quad(quad, background);
            }
        }
    }

    fn mouse_interaction(
        &self,
        _tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &Renderer,
    ) -> mouse::Interaction {
        if cursor.is_over(layout.bounds()) && self.enabled && self.on_press.is_some() {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::default()
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        let child = tree.children.first_mut()?;
        let content = layout.children().next()?;
        self.content
            .as_widget_mut()
            .overlay(child, content, renderer, viewport, translation)
    }
}

impl<'a, Message, Renderer> From<Button<'a, Message, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: Clone + 'a,
    Renderer: svg::Renderer + image::Renderer<Handle = image::Handle> + 'a,
{
    /// The button's widget: its icon, where set, before the label,
    /// `button.icon_text_gap` from it and centred on it, the two at least
    /// the least content size; from right to left the row mirrored, as
    /// Breeze's (K246). Where the theme states `typography.text_metrics`
    /// `QtFontMetrics`, left to right, the icon and a one-line label lie
    /// where KDE's Qt lays a push button's, a toolbar button's as a tool
    /// button's with its text beside its icon (K325, K350).
    fn from(button: Button<'a, Message, Renderer>) -> Self {
        let paint = Rc::new(Cell::new(ButtonPaint::default()));
        let at_rest = button.icon.as_ref().is_some_and(|icon| icon.own_colors);
        let own_colors = [
            at_rest,
            (button.over_icon.as_ref()).map_or(at_rest, |icon| icon.own_colors),
        ];
        let over = button.over_icon.map(|icon| icon.handle);
        let icon = button.icon.map(|icon| {
            Element::new(IconLeaf {
                handle: icon.handle,
                over,
                size: button.look.icon_size,
                paint: Paint::Button(Rc::clone(&paint)),
            })
        });
        let (mut title, mut arrow_at) = (None, None);
        let padding = match &button.arrow_box {
            Some(around) => around.padding(button.padding),
            None => button.padding,
        };
        let beside = button.qt && !button.rtl && button.arrow.is_none();
        let centres_label = button.label.is_some()
            && button.arrow.is_none()
            && match icon {
                Some(_) => beside,
                None => button.kind != ButtonKind::Toolbar,
            };
        let content: Element<'a, Message, Theme, Renderer> =
            match (icon, button.label, button.arrow) {
                (_, label, Some((arrow, trailing))) => {
                    let label = label.unwrap_or_else(|| iced_widget::Space::new().into());
                    let arrow: Element<'a, Message, Theme, Renderer> = match &button.arrow_box {
                        Some(around) => {
                            let size = around.size();
                            iced_widget::container(arrow)
                                .center_x(Length::Fixed(size.width))
                                .center_y(Length::Fixed(size.height))
                                .into()
                        }
                        None => arrow,
                    };
                    let row = iced_widget::Row::new()
                        .spacing(button.gap)
                        .align_y(iced_core::alignment::Vertical::Center)
                        .width(Length::Fill)
                        .height(Length::Fill);
                    let rest = || iced_widget::Space::new().width(Length::Fill);
                    let row = match (trailing, button.rtl) {
                        (true, false) => {
                            (title, arrow_at) = (Some(0), Some(2));
                            row.push(label).push(rest()).push(arrow)
                        }
                        (true, true) => {
                            (title, arrow_at) = (Some(2), Some(0));
                            row.push(arrow).push(rest()).push(label)
                        }
                        (false, false) => {
                            (title, arrow_at) = (Some(1), Some(0));
                            row.push(arrow).push(label)
                        }
                        (false, true) => {
                            (title, arrow_at) = (Some(1), Some(2));
                            row.push(rest()).push(label).push(arrow)
                        }
                    };
                    row.into()
                }
                (Some(icon), Some(label), None) if beside => Element::new(beside::BesideIcon::new(
                    icon,
                    label,
                    button.gap,
                    button.kind == ButtonKind::Toolbar,
                )),
                (Some(icon), Some(label), None) => {
                    let row = iced_widget::Row::new()
                        .spacing(button.gap)
                        .align_y(iced_core::alignment::Vertical::Center);
                    if button.rtl {
                        row.push(label).push(icon).into()
                    } else {
                        row.push(icon).push(label).into()
                    }
                }
                (Some(icon), None, None) => icon,
                (None, Some(label), None) => match button.label_spaces {
                    Some((spaces, (whole_pixels, qt))) => Element::new(spaced::Spaced {
                        label,
                        spaces,
                        whole_pixels,
                        qt,
                    }),
                    None => label,
                },
                (None, None, None) => iced_widget::Space::new().into(),
            };
        let arrow_box = button.arrow_box.zip(arrow_at);
        let enabled = button.enabled.unwrap_or(button.on_press.is_some());
        let style = if button.checked && button.kind.draws_checked() {
            button.checked_style
        } else {
            button.style
        };
        Element::new(ButtonWidget {
            content: floored(content, button.min, padding),
            on_press: button.on_press,
            enabled,
            checked: button.checked,
            id: button.id,
            style,
            look: *button.look,
            padding,
            margin: button.margin,
            circle: button.kind == ButtonKind::Toolbar && button.tool.is_none(),
            icon: paint,
            own_colors,
            accepts: button.kind == ButtonKind::Default,
            accepting: button.kind == ButtonKind::Default || button.accepting,
            title,
            arrow_box,
            expanded: button.expanded,
            mnemonic: button.mnemonic,
            centres_label,
            opens: button.opens,
        })
    }
}

#[cfg(test)]
mod sides_tests;
#[cfg(test)]
mod tests;
