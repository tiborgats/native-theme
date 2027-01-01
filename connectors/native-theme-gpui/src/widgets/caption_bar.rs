//! [`TitleBar`]: gpui-component's `TitleBar` with the window's caption
//! buttons laid out as the theme's `window.caption_layout` states them, in
//! the title bar's direction (kde-more.md K915, K972).

use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, Corners, Decorations, DefiniteLength, Hsla,
    InteractiveElement as _, IntoElement, MouseButton, ParentElement, Pixels, RenderOnce, Role,
    SharedString, Stateful, StatefulInteractiveElement as _, StyleRefinement, Styled, Window,
    canvas, div, prelude::FluentBuilder as _, px,
};
use gpui_component::{ActiveTheme as _, Icon, IconName, Sizable as _, TITLE_BAR_HEIGHT};
use native_theme::{
    CaptionButtonKind, Direction, IconStated, IconStyle, Paint, PartStated, PartStyle, Stroke,
    WidgetState,
};

use super::{FrameParts, PartFrame, ThemeSource};
use crate::{Mapped, Unmapped};

mod faded;
mod title;

use faded::Faded;

/// gpui-component's title bar's left padding, where the application states
/// none (title_bar.rs, `TITLE_BAR_LEFT_PADDING`): the buttons at the bar's
/// left end stand after it, and on macOS the system's lie over it.
#[cfg(not(target_os = "macos"))]
const OWN_LEFT_PADDING: Pixels = px(12.);
#[cfg(target_os = "macos")]
const OWN_LEFT_PADDING: Pixels = px(80.);

/// The names assistive technology reads for the caption buttons, which
/// have only an icon. English, as gpui-component's own `en` labels
/// (locales/ui.yml, `TitleBar`), unless the application sets its own
/// ([`TitleBar::labels`]): component's translations are its own.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct CaptionLabels {
    /// "Minimize".
    pub minimize: SharedString,
    /// "Maximize".
    pub maximize: SharedString,
    /// "Restore".
    pub restore: SharedString,
    /// "Close".
    pub close: SharedString,
}

impl Default for CaptionLabels {
    fn default() -> Self {
        Self {
            minimize: "Minimize".into(),
            maximize: "Maximize".into(),
            restore: "Restore".into(),
            close: "Close".into(),
        }
    }
}

impl CaptionLabels {
    fn of(&self, kind: CaptionButtonKind) -> SharedString {
        match kind {
            CaptionButtonKind::Minimize => self.minimize.clone(),
            CaptionButtonKind::Restore => self.restore.clone(),
            CaptionButtonKind::Close => self.close.clone(),
            _ => self.maximize.clone(),
        }
    }
}

/// A caption button's look: `window.caption_button(kind, state)`'s least
/// size, margin, solid fill and pill corners, and
/// `window.caption_icon(kind, state)`'s colour, at rest, under the pointer
/// and pressed, and the icon's size at rest. Under KWin's decoration
/// (`kwin`) a hovered or pressed state whose fill is unstated is drawn as
/// the button at rest; elsewhere each one unstated is gpui-component's own
/// (title_bar.rs, `WindowControl`). An icon size a
/// state states apart from the resting one is refused
/// ([`ButtonLook::from_states`]): gpui-component's `Icon` is drawn at one
/// size. gpui draws each state's look in the frame it begins, so a stated
/// change at once (no fades, or a transition of 0 ms) is drawn as stated; a
/// fill that changes over a transition is a [`PartFrame`]'s (`faded`).
#[derive(Clone, Debug, PartialEq)]
pub(super) struct ButtonLook {
    pub(super) size: [[Option<Pixels>; 2]; 3],
    pub(super) margin: [[Option<Pixels>; 4]; 3],
    pub(super) fill: [Option<Hsla>; 3],
    /// Whether the state's fill is a pill (`CornerRadius::Pill`).
    pub(super) pill: [bool; 3],
    /// The share of the button's box a pill fill spans, centred: KWin's
    /// circle, 0.9 of the box's shorter side ([`KWIN_LIT_CIRCLE`]), where
    /// the theme states `window.window_icon_rule` `KWinDecoration`; else
    /// the whole box.
    pub(super) pill_share: f32,
    /// Whether the theme states KWin's decoration
    /// (`window.window_icon_rule` `KWinDecoration`): a hovered or pressed
    /// state whose fill it leaves unstated is then drawn as the button at
    /// rest, no fill and the resting glyph, as core states the glyph's lit
    /// colour only beside a fill.
    pub(super) kwin: bool,
    /// The part at rest, under the pointer and pressed, where its pill fill
    /// changes over a `transition` (adwaita: 200 ms), drawn on the whole box
    /// in place of `fill`'s; `None` where it changes at once.
    pub(super) faded: Option<Box<FrameParts>>,
    pub(super) icon_size: Option<Pixels>,
    pub(super) icon_color: [Option<Hsla>; 3],
}

/// The share of a caption button's box KWin's hover and press circle
/// spans, centred (kde-more.md K1124: a filled circle 0.9 B across in a
/// button B square), as `WindowIconRule::KWinDecoration` states it.
pub(super) const KWIN_LIT_CIRCLE: f32 = 0.9;

/// The pointer's states a caption button is drawn in: at rest, under the
/// pointer, pressed.
const POINTER: [WidgetState; 3] = [
    WidgetState::NONE,
    WidgetState::HOVER,
    WidgetState::HOVER.union(WidgetState::PRESSED),
];

/// The homes of the caption button `kind`'s part and icon.
fn homes(kind: CaptionButtonKind) -> (&'static str, &'static str) {
    match kind {
        CaptionButtonKind::Minimize => (
            "window.caption_button(Minimize)",
            "window.caption_icon(Minimize)",
        ),
        CaptionButtonKind::Restore => (
            "window.caption_button(Restore)",
            "window.caption_icon(Restore)",
        ),
        CaptionButtonKind::Close => ("window.caption_button(Close)", "window.caption_icon(Close)"),
        _ => (
            "window.caption_button(Maximize)",
            "window.caption_icon(Maximize)",
        ),
    }
}

impl ButtonLook {
    /// The look of the caption button `kind` of `r`.
    ///
    /// # Errors
    ///
    /// As [`from_states`](Self::from_states), and at the part's home where
    /// KWin's circle would change over a transition.
    pub(super) fn of(r: &native_theme::ResolvedTheme, kind: CaptionButtonKind) -> Mapped<Self> {
        let look = Self::from_states(
            |state| r.window.caption_button(kind, state),
            |state| r.window.caption_icon(kind, state),
            homes(kind),
        )?;
        Ok(
            if r.window.window_icon_rule == Some(native_theme::WindowIconRule::KWinDecoration) {
                if look.faded.is_some() {
                    return Err(Unmapped(homes(kind).0));
                }
                Self {
                    pill_share: KWIN_LIT_CIRCLE,
                    kwin: true,
                    ..look
                }
            } else {
                look
            },
        )
    }

    /// The look of a caption button whose part in each state is `part`'s and
    /// its icon `icon`'s, their homes `homes` (the part's, the icon's).
    ///
    /// # Errors
    ///
    /// [`Unmapped`] at the part's or the icon's home where it states a
    /// property the button does not draw (any but the least size, the
    /// margin, a solid fill, no line, pill corners, the icon's size and
    /// colour, a change at once: no fades, or a transition of 0 ms where no
    /// fades are stated, and a transition of a fill stated in a pill in
    /// every state), corners other than a circular pill, a most size other
    /// than its least, a fill of layers, a size that is not finite and 0 or
    /// more, or an icon size under the pointer or pressed other than the
    /// resting one.
    pub(super) fn from_states(
        part: impl Fn(WidgetState) -> PartStyle,
        icon: impl Fn(WidgetState) -> IconStyle,
        (part_home, icon_home): (&'static str, &'static str),
    ) -> Mapped<Self> {
        let drawn = PartStated::FILL
            | PartStated::STROKE
            | PartStated::MARGIN_TOP
            | PartStated::MARGIN_RIGHT
            | PartStated::MARGIN_BOTTOM
            | PartStated::MARGIN_LEFT
            | PartStated::CORNERS
            | PartStated::TRANSITION
            | PartStated::FADES;
        let drawn_icon = IconStated::SIZE | IconStated::COLOR | IconStated::FADES;
        let at_once = |part: &PartStyle| match part.stated_fades() {
            Some(fades) => fades.is_empty(),
            None => {
                !part.stated.contains(PartStated::TRANSITION)
                    || part
                        .transition
                        .as_ref()
                        .is_none_or(|t| t.duration_ms == 0 && t.delay_ms == 0)
            }
        };
        let pill = |part: &PartStyle| {
            part.stated.contains(PartStated::CORNERS).then_some(
                part.corners.radius == native_theme::CornerRadius::Pill
                    && part.corners.curve == native_theme::CornerCurve::Circular,
            )
        };
        let length = |value: f32, home: &'static str| {
            if value.is_finite() && value >= 0.0 {
                Ok(px(value))
            } else {
                Err(Unmapped(home))
            }
        };
        let [rest, hovered, pressed] = POINTER.map(&part);
        let parts = FrameParts {
            rest,
            hovered,
            pressed,
        };
        let all = [&parts.rest, &parts.hovered, &parts.pressed];
        let over_time = all.iter().any(|part| !at_once(part))
            && all.iter().all(|part| {
                part.stated_fades().is_none()
                    && part.stated.contains(PartStated::FILL)
                    && pill(part) == Some(true)
            });
        let faded = if over_time {
            PartFrame::answering("native-caption-lit", &parts, part_home)?;
            Some(Box::new(parts))
        } else {
            None
        };
        let resting_icon = icon(WidgetState::NONE);
        let icon_size = if resting_icon.stated.contains(IconStated::SIZE) {
            Some(length(resting_icon.size, icon_home)?)
        } else {
            None
        };
        let mut look = Self {
            size: [[None; 2]; 3],
            margin: [[None; 4]; 3],
            fill: [None; 3],
            pill: [false; 3],
            pill_share: 1.0,
            kwin: false,
            faded,
            icon_size,
            icon_color: [None; 3],
        };
        for (at, state) in POINTER.into_iter().enumerate() {
            let part = part(state);
            let icon = icon(state);
            let undrawn = !part.stated.difference(drawn).is_empty()
                || (part.stated.contains(PartStated::STROKE) && part.stroke != Stroke::None)
                || (!at_once(&part) && look.faded.is_none())
                || pill(&part) == Some(false)
                || (part.max_size[0].is_some() && part.max_size[0] != part.min_size[0])
                || (part.max_size[1].is_some() && part.max_size[1] != part.min_size[1]);
            if undrawn {
                return Err(Unmapped(part_home));
            }
            if !icon.stated.difference(drawn_icon).is_empty()
                || icon.stated_fades().is_some_and(|fades| !fades.is_empty())
            {
                return Err(Unmapped(icon_home));
            }
            if let Some(slot) = look.pill.get_mut(at) {
                *slot = pill(&part) == Some(true);
            }
            if icon.stated.contains(IconStated::SIZE)
                && Some(length(icon.size, icon_home)?) != look.icon_size
            {
                return Err(Unmapped(icon_home));
            }
            let fill = if part.stated.contains(PartStated::FILL) {
                Some(match part.fill {
                    Paint::None => gpui::transparent_black(),
                    Paint::Solid(color) => crate::hsla(color),
                    Paint::Complex(_) => return Err(Unmapped(part_home)),
                })
            } else {
                None
            };
            let mut size = [None; 2];
            for (slot, side) in size.iter_mut().zip(part.min_size) {
                *slot = side.map(|side| length(side, part_home)).transpose()?;
            }
            let side = |flag: PartStated, value: f32| {
                part.stated
                    .contains(flag)
                    .then(|| length(value, part_home))
                    .transpose()
            };
            let margin = [
                side(PartStated::MARGIN_TOP, part.margin.top)?,
                side(PartStated::MARGIN_RIGHT, part.margin.right)?,
                side(PartStated::MARGIN_BOTTOM, part.margin.bottom)?,
                side(PartStated::MARGIN_LEFT, part.margin.left)?,
            ];
            let color = icon
                .stated
                .contains(IconStated::COLOR)
                .then(|| crate::hsla(icon.color));
            if let (Some(s), Some(m), Some(f), Some(c)) = (
                look.size.get_mut(at),
                look.margin.get_mut(at),
                look.fill.get_mut(at),
                look.icon_color.get_mut(at),
            ) {
                (*s, *m, *f, *c) = (size, margin, fill, color);
            }
        }
        Ok(look)
    }
}

/// The caption looks of `r` the connector's [`TitleBar`] does not draw, by
/// their homes: of each button `window.caption_layout` names (maximise and
/// restore both where it names one), a property the button does not draw
/// (`ButtonLook::from_states`). Where one is named the bar draws
/// gpui-component's own controls in place of the theme's. Empty where `r`
/// states no layout; of the presets that state one, the macOS ones state a
/// line, which no button here draws.
#[must_use]
pub fn caption_unmapped(r: &native_theme::ResolvedTheme) -> Vec<Unmapped> {
    let Some(layout) = r.window.caption_layout.as_ref() else {
        return Vec::new();
    };
    let named = |kind: CaptionButtonKind| {
        layout
            .leading
            .iter()
            .chain(layout.trailing.iter())
            .any(|k| {
                *k == kind
                    || matches!(
                        (*k, kind),
                        (CaptionButtonKind::Maximize, CaptionButtonKind::Restore)
                            | (CaptionButtonKind::Restore, CaptionButtonKind::Maximize)
                    )
            })
    };
    [
        CaptionButtonKind::Minimize,
        CaptionButtonKind::Maximize,
        CaptionButtonKind::Restore,
        CaptionButtonKind::Close,
    ]
    .into_iter()
    .filter(|kind| named(*kind))
    .filter_map(|kind| ButtonLook::of(r, kind).err())
    .collect()
}

/// The line `r` states round a window tiled at an edge (`window.tiled.line`,
/// `window.tiled.line_inset`), which nothing draws in a window that draws its
/// own frame: gpui-component's `Root` draws that frame, and its line is one
/// of 1 px just inside the edge at each side that is not tiled, in
/// `Theme::window_border`, one colour for every window and every state of it
/// (`window_border.rs`, `WindowBorder`), where the connector's `to_theme`
/// puts the normal frame's. `None` where the theme states none: the tiled
/// frame's line is then the normal one's.
#[must_use]
pub fn tiled_line_unmapped(r: &native_theme::ResolvedTheme) -> Option<Unmapped> {
    let tiled = r.window.tiled.as_ref()?;
    tiled.line.as_ref().map(|_| Unmapped("window.tiled.line"))
}

/// The caption buttons a theme lays out: each end's in its list's order
/// with its look, the title bar's direction, and whether the window is
/// maximised (its maximise button then the restore one).
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Caption {
    pub(super) leading: Vec<(CaptionButtonKind, ButtonLook)>,
    pub(super) trailing: Vec<(CaptionButtonKind, ButtonLook)>,
    pub(super) direction: Direction,
}

impl Caption {
    /// The caption of `r` in a window `maximized` or not, of the buttons
    /// `supported` keeps; `None` where `r` states no `window.caption_layout`.
    /// The window's icon of the layout is left out: it is the application's,
    /// [`window_icon`](crate::icons::window_icon).
    pub(super) fn of(
        r: &native_theme::ResolvedTheme,
        maximized: bool,
        supported: gpui::WindowControls,
    ) -> Mapped<Option<Self>> {
        let Some(layout) = r.window.caption_layout.as_ref() else {
            return Ok(None);
        };
        let end = |kinds: &[CaptionButtonKind]| -> Mapped<Vec<(CaptionButtonKind, ButtonLook)>> {
            kinds
                .iter()
                .filter_map(|kind| match kind {
                    CaptionButtonKind::Minimize => supported.minimize.then_some(*kind),
                    CaptionButtonKind::Maximize | CaptionButtonKind::Restore => {
                        supported.maximize.then_some(if maximized {
                            CaptionButtonKind::Restore
                        } else {
                            CaptionButtonKind::Maximize
                        })
                    }
                    CaptionButtonKind::Close => Some(*kind),
                    _ => None,
                })
                .map(|kind| ButtonLook::of(r, kind).map(|look| (kind, look)))
                .collect()
        };
        Ok(Some(Self {
            leading: end(&layout.leading)?,
            trailing: end(&layout.trailing)?,
            direction: r.context.title_bar_direction(),
        }))
    }
}

/// What a press on a caption button calls where it closes the window.
type OnClose = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// gpui-component's `TitleBar` (`gpui_component::TitleBar`), with the
/// window's caption buttons laid out as the theme states them.
///
/// Where the installed theme states `window.caption_layout` (kde-breeze:
/// minimise, maximise and close at the trailing end, kde-more.md K915), on
/// Linux in a window that draws its own decoration, gpui-component's window
/// controls are turned off and the bar draws its own: each end's buttons in
/// the list's order from that end, in the title bar's direction
/// ([`ThemeContext::title_bar_direction`](native_theme::ThemeContext::title_bar_direction)):
/// from right to left the trailing end is the left one and its list runs
/// from right to left, close the leftmost, the bar mirrored whole, so that
/// end stands at the bar's left edge with no padding (K972, K987). A
/// button answers a left press alone. A button is drawn only
/// where the window says it supports it (`Window::window_controls`; close
/// always, as gpui-component's), and calls gpui's own window action:
/// minimise, zoom (maximise or restore), or close, `window.remove_window()`
/// or [`on_close_window`](Self::on_close_window)'s. The window's icon of the
/// layout is the application's child, [`window_icon`](crate::icons::window_icon).
/// The children stand between the two ends, spaced as gpui-component's bar
/// spaces them (`justify_between`): one group at the start and one at the
/// end, so the icon and the title are given as one child. A title given
/// with [`title`](Self::title) stands where `window.title_align` says.
///
/// Each button's size, margin and fill at rest, under the pointer and
/// pressed are `window.caption_button(kind, state)`'s, its icon's colour
/// `window.caption_icon(kind, state)`'s and its size the resting one's (a
/// state's other size is refused). Where the theme states
/// `window.window_icon_rule` `KWinDecoration`, a hovered or pressed state
/// whose fill is unstated is drawn as the button at rest (no fill, the
/// resting glyph); elsewhere each one unstated is gpui-component's own
/// (title_bar.rs, `WindowControl`: as wide as `TITLE_BAR_HEIGHT`, the
/// bar's height, the hover and pressed colours `secondary_hover`,
/// `secondary_active`, `danger` and `danger_active` for close, the icon
/// `Small`). A pill fill is drawn as a circle of 0.9 of the box's shorter
/// side, centred, where the theme states `KWinDecoration` (kde-breeze: the
/// hover and press fills and the glyph in the bar's fill while lit, at
/// once, kde-more.md K1124 to K1128), else on the whole box, and where the
/// theme states a transition of it, it goes over it (adwaita: 200 ms,
/// gnome-rows.md GN-84.9); the restore
/// glyph stands in a maximised window (K1129). While the window is
/// inactive the looks are those of the theme given to
/// [`inactive`](Self::inactive), where one is (K1125: kde-breeze's close
/// hovered #da4453 there). Under an invalid title text the system's colours
/// state ([`system_colors`](Self::system_colors)) the glyphs KWin leaves
/// out are left out. A translucent fill or glyph is laid over the bar's
/// fill, as KWin lays it. Where the theme states
/// `window.inactive_content_opacity`, the children, and not the title given
/// with [`title`](Self::title), are drawn at it while the window is
/// inactive, each laid out as in an active one; gpui has no opacity of a
/// group, so where two parts of a child overlap the lower one shows through.
///
/// In a full-screen window nothing of the bar is drawn, its children
/// included, and it takes no room where the theme states
/// `window.fullscreen_title_bar` `false` (kde-breeze, kde-more.md K107),
/// whoever decorates the window; elsewhere it stays, as gpui-component's.
///
/// Under a theme that states no layout, a property the button does not
/// draw (named by [`caption_unmapped`]), or none installed, and on every other platform or decoration, it
/// is gpui-component's bar with its own controls (on Linux laid out by
/// `App::button_layout`, which no API sets).
pub struct TitleBar {
    style: StyleRefinement,
    children: Vec<AnyElement>,
    on_close_window: Option<OnClose>,
    labels: CaptionLabels,
    inactive: Option<Rc<native_theme::ResolvedTheme>>,
    title_text_invalid: [bool; 2],
    /// The title and how many children were given before it.
    title: Option<(usize, AnyElement)>,
}

impl Default for TitleBar {
    fn default() -> Self {
        Self::new()
    }
}

impl TitleBar {
    /// A title bar of no children.
    #[must_use]
    pub fn new() -> Self {
        Self {
            style: StyleRefinement::default(),
            children: Vec::new(),
            on_close_window: None,
            labels: CaptionLabels::default(),
            inactive: None,
            title_text_invalid: [false; 2],
            title: None,
        }
    }

    /// The system's colours the installed theme was resolved from (KDE:
    /// `SystemOverrides::colors_for` the theme's scheme and contrast). Where
    /// [`OsColors::kde_title_text_invalid`](native_theme::OsColors::kde_title_text_invalid)
    /// is set for the window's state, active or inactive, KWin draws no
    /// minimize, maximize or restore glyph and no resting close glyph
    /// (kde-more.md K1235, K1242), and the bar's own caption buttons draw no
    /// minimize, maximize or restore glyph and the close glyph only in a
    /// state whose colour the theme states: the theme leaves those colours
    /// unstated there, which it cannot tell apart from colours merely
    /// unstated, and no colour stands in for them. Without it every glyph is
    /// drawn.
    #[must_use]
    pub fn system_colors(mut self, colors: &native_theme::OsColors) -> Self {
        self.title_text_invalid = colors.kde_title_text_invalid;
        self
    }

    /// The theme resolved for an inactive window
    /// (`ThemeContext::window_active` false), as
    /// [`geometry::title_bar_inactive`](crate::geometry::title_bar_inactive)
    /// takes it: while the window is inactive the bar's own caption buttons
    /// take their looks from it. Without it they keep the installed theme's.
    #[must_use]
    pub fn inactive(mut self, inactive: Rc<native_theme::ResolvedTheme>) -> Self {
        self.inactive = Some(inactive);
        self
    }

    /// What the close button calls in place of `window.remove_window()`
    /// (gpui-component's `TitleBar::on_close_window`, Linux only).
    #[must_use]
    pub fn on_close_window(
        mut self,
        f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_close_window = Some(Rc::new(f));
        self
    }

    /// The window's title, where the theme places it
    /// (`window.title_align`): at the leading end, after the caption buttons
    /// there and the children given before this call; in the middle of the
    /// bar; or at the trailing end, before the buttons there. The children
    /// given after this call stand at the trailing end. Between
    /// gpui-component's own controls, which no padding of the bar tells, the
    /// middle is that of the room they leave. Under a theme that states no
    /// place it is a child among the others, as `child` gives it.
    #[must_use]
    pub fn title(mut self, title: impl IntoElement) -> Self {
        self.title = Some((self.children.len(), title.into_any_element()));
        self
    }

    /// The names the bar's own caption buttons are read by.
    #[must_use]
    pub fn labels(mut self, labels: CaptionLabels) -> Self {
        self.labels = labels;
        self
    }
}

impl Styled for TitleBar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for TitleBar {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for TitleBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let none_at_fullscreen = ThemeSource::of(cx)
            .and_then(|t| t.look(|r| Ok(r.window.fullscreen_title_bar)))
            .flatten()
            == Some(false);
        if none_at_fullscreen && window.is_fullscreen() {
            return gpui::Empty.into_any_element();
        }
        let own = cfg!(target_os = "linux")
            && matches!(window.window_decorations(), Decorations::Client { .. });
        let maximized = window.is_maximized();
        let supported = window.window_controls();
        let active = window.is_window_active();
        let inactive = self.inactive.clone().filter(|_| !active);
        let [active_glyphless, inactive_glyphless] = self.title_text_invalid;
        let glyphless = if active {
            active_glyphless
        } else {
            inactive_glyphless
        };
        let caption = own
            .then(|| {
                ThemeSource::of(cx).and_then(|t| {
                    t.look(|r| Caption::of(inactive.as_deref().unwrap_or(r), maximized, supported))
                })
            })
            .flatten()
            .flatten();
        let mut bar = gpui_component::TitleBar::new();
        *bar.style() = self.style;
        if let Some(close) = self.on_close_window.clone() {
            bar = bar.on_close_window(move |event, window, cx| close(event, window, cx));
        }
        // Where the title stands and its bar's direction, as the theme states
        // them; elsewhere it is one of the children.
        let place = ThemeSource::of(cx)
            .and_then(|t| {
                t.look(|r| {
                    let rtl = r.context.title_bar_direction() == Direction::Rtl;
                    Ok(r.window.title_align.map(|place| (place, rtl)))
                })
            })
            .flatten();
        // The application's own content fades while the window is inactive.
        let dim = ThemeSource::of(cx)
            .filter(|_| !active)
            .and_then(|t| {
                t.look(|r| {
                    let r = inactive.as_deref().unwrap_or(r);
                    Ok(r.window.inactive_content_opacity)
                })
            })
            .flatten()
            .filter(|opacity| opacity.is_finite());
        let mut children = self.children;
        if let Some(dim) = dim {
            let faded = |child| Faded::new(child, dim.clamp(0.0, 1.0)).into_any_element();
            children = children.into_iter().map(faded).collect();
        }
        let titled = match (self.title, place) {
            (Some((at, title)), Some((place, rtl))) => {
                let after = children.split_off(at.min(children.len()));
                let before = std::mem::take(&mut children);
                let titled = title::Titled {
                    before,
                    title,
                    after,
                    place,
                };
                Some((titled, rtl))
            }
            (Some((at, title)), None) => {
                children.insert(at.min(children.len()), title);
                None
            }
            (None, _) => None,
        };
        let Some(caption) = caption else {
            let Some((titled, rtl)) = titled else {
                return bar.children(children).into_any_element();
            };
            // Component pads the start edge, on Linux and macOS the left one.
            let padded = !rtl || cfg!(any(target_os = "linux", target_os = "macos"));
            let edges = title::Edges {
                inset: if padded {
                    left_inset(&mut bar, window)
                } else {
                    Pixels::ZERO
                },
                left: None,
                right: None,
            };
            return bar.child(titled.row(rtl, edges)).into_any_element();
        };
        let radii = gpui_component::window_corner_radii(window, cx);
        let rtl = caption.direction == Direction::Rtl;
        let (mut left, mut right) = if rtl {
            (caption.trailing, caption.leading)
        } else {
            (caption.leading, caption.trailing)
        };
        if rtl {
            left.reverse();
            right.reverse();
        }
        // From right to left KWin mirrors the whole bar (kde-more.md K972,
        // K987): the left group stands at the left edge, as the right one
        // does from left to right, where gpui-component lays no padding.
        if rtl && !left.is_empty() {
            bar = bar.pl(px(0.));
        }
        let left_inset = left_inset(&mut bar, window);
        let left_count = left.len();
        let right_count = right.len();
        let buttons = |kinds: Vec<(CaptionButtonKind, ButtonLook)>,
                       corner: &dyn Fn(usize) -> Corners<Pixels>,
                       cx: &App| {
            kinds
                .into_iter()
                .enumerate()
                .map(|(at, (kind, look))| {
                    caption_button(
                        kind,
                        look,
                        glyphless,
                        self.labels.of(kind),
                        self.on_close_window.clone(),
                        corner(at),
                        cx,
                    )
                })
                .collect::<Vec<_>>()
        };
        let left_corner = |at: usize| Corners {
            top_left: if at == 0 {
                px((f32::from(radii.top_left) - f32::from(left_inset)).max(0.))
            } else {
                px(0.)
            },
            ..Corners::default()
        };
        let right_corner = |at: usize| Corners {
            top_right: if right_count.checked_sub(1) == Some(at) {
                radii.top_right
            } else {
                px(0.)
            },
            ..Corners::default()
        };
        // A button whose top margin alone the theme states stands that far
        // below the bar's top (kde-more.md K1109); one of a margin above and
        // below is centred in the bar with them (gnome-rows.md GN-19: a box
        // of 34 at 6 in a bar of 46).
        let from_top = left
            .iter()
            .chain(right.iter())
            .any(|(_, look)| matches!(look.margin[0], [Some(_), _, None, _]));
        let left = buttons(left, &left_corner, cx);
        let right = buttons(right, &right_corner, cx);
        let end = |id: &'static str, buttons: Vec<Stateful<gpui::Div>>| {
            div()
                .id(id)
                .debug_selector(move || id.into())
                .flex()
                .flex_row()
                .flex_shrink_0()
                .map(|end| {
                    if from_top {
                        end.items_start()
                    } else {
                        end.items_center()
                    }
                })
                .h_full()
                .children(buttons)
        };
        let left = (left_count > 0).then(|| end("native-caption-left", left));
        let right = (right_count > 0).then(|| end("native-caption-right", right));
        let bar = bar.window_controls(false);
        if let Some((titled, _)) = titled {
            let edges = title::Edges {
                inset: left_inset,
                left: left.map(IntoElement::into_any_element),
                right: right.map(IntoElement::into_any_element),
            };
            return bar.child(titled.row(rtl, edges)).into_any_element();
        }
        bar.children(left)
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_1()
                    .h_full()
                    .items_center()
                    .justify_between()
                    .children(children),
            )
            .children(right)
            .into_any_element()
    }
}

/// How far gpui-component's title bar `bar` stands off its left edge: the
/// padding the application states, else component's own.
fn left_inset(bar: &mut gpui_component::TitleBar, window: &Window) -> Pixels {
    match bar.style().padding.left {
        Some(DefiniteLength::Absolute(length)) => length.to_pixels(window.rem_size()),
        _ => OWN_LEFT_PADDING,
    }
}

/// A caption button's least size and margin in one state, each side `None`
/// where unstated.
type ButtonBox = ([Option<Pixels>; 2], [Option<Pixels>; 4]);

/// `style` with the size and the margin of `button_box` set where stated.
fn sized<S: Styled>(mut style: S, (size, margin): ButtonBox) -> S {
    let [width, height] = size;
    let [top, right, bottom, left] = margin;
    let refinement = style.style();
    if let Some(width) = width {
        refinement.size.width = Some(width.into());
    }
    if let Some(height) = height {
        refinement.size.height = Some(height.into());
    }
    for (side, value) in [
        (&mut refinement.margin.top, top),
        (&mut refinement.margin.right, right),
        (&mut refinement.margin.bottom, bottom),
        (&mut refinement.margin.left, left),
    ] {
        if let Some(value) = value {
            *side = Some(value.into());
        }
    }
    style
}

/// A lit state's fill and glyph, of its stated `(fill, glyph)`, the glyph
/// stated at rest and gpui-component's `(fill, glyph)` for the state. Under
/// KWin's decoration (`kwin`) a state whose fill the theme leaves unstated
/// is drawn as the button at rest, no fill and the resting glyph, and a
/// stated fill whose glyph is unstated keeps the resting glyph (core's
/// `caption_button`, `caption_icon`: the lit close glyph is stated at
/// Breeze's #da4453 alone, the minimize glyph without a Header group not
/// at all; kde-more.md K1152). Elsewhere what is unstated is
/// gpui-component's.
pub(super) fn lit_look(
    kwin: bool,
    (fill, ink): (Option<Hsla>, Option<Hsla>),
    rest_ink: Option<Hsla>,
    (own, own_ink): (Hsla, Hsla),
) -> (Hsla, Hsla) {
    match fill {
        None if kwin => (gpui::transparent_black(), rest_ink.unwrap_or(own_ink)),
        Some(fill) if kwin => (fill, ink.or(rest_ink).unwrap_or(own_ink)),
        _ => (fill.unwrap_or(own), ink.unwrap_or(own_ink)),
    }
}

/// The glyph's colour at rest, under the pointer and pressed of the caption
/// button `kind`, its colours as stated `stated` and as drawn otherwise
/// `drawn` (`None` at rest: the bar's text colour); `None` where no glyph
/// is drawn. Under an invalid title text (`glyphless`,
/// [`TitleBar::system_colors`]) KWin draws no minimize, maximize or
/// restore glyph and no resting close glyph (kde-more.md K1235, K1242):
/// none of the first three, and the close glyph only in the states whose
/// colour is stated, a state without one drawn clear.
pub(super) fn glyph_inks(
    kind: CaptionButtonKind,
    glyphless: bool,
    stated: [Option<Hsla>; 3],
    drawn: [Option<Hsla>; 3],
) -> Option<[Option<Hsla>; 3]> {
    if !glyphless {
        return Some(drawn);
    }
    (kind == CaptionButtonKind::Close)
        .then(|| stated.map(|ink| Some(ink.unwrap_or_else(gpui::transparent_black))))
}

/// The caption button `kind` drawn in `look`, its glyphs as [`glyph_inks`]
/// gives them under `glyphless`, read by `label`, its corners
/// rounded `corners` where they meet the window's: it calls gpui's window
/// action for `kind`, closing through `on_close` where given.
pub(super) fn caption_button(
    kind: CaptionButtonKind,
    look: ButtonLook,
    glyphless: bool,
    label: SharedString,
    on_close: Option<OnClose>,
    corners: Corners<Pixels>,
    cx: &App,
) -> Stateful<gpui::Div> {
    let (id, icon) = match kind {
        CaptionButtonKind::Minimize => ("native-caption-minimize", IconName::WindowMinimize),
        CaptionButtonKind::Restore => ("native-caption-restore", IconName::WindowRestore),
        CaptionButtonKind::Close => ("native-caption-close", IconName::WindowClose),
        _ => ("native-caption-maximize", IconName::WindowMaximize),
    };
    let theme = cx.theme();
    let (own_hover, own_pressed, own_ink) = if kind == CaptionButtonKind::Close {
        (theme.danger, theme.danger_active, theme.danger_foreground)
    } else {
        (
            theme.secondary_hover,
            theme.secondary_active,
            theme.secondary_foreground,
        )
    };
    let [rest_fill, hover_fill, pressed_fill] = look.fill;
    let [rest_ink, hover_ink, pressed_ink] = look.icon_color;
    let lit_or_rest = |fill: Option<Hsla>, ink: Option<Hsla>, own: Hsla| {
        lit_look(look.kwin, (fill, ink), rest_ink, (own, own_ink))
    };
    let hover = lit_or_rest(hover_fill, hover_ink, own_hover);
    let pressed = lit_or_rest(pressed_fill, pressed_ink, own_pressed);
    let inks = glyph_inks(
        kind,
        glyphless,
        look.icon_color,
        [rest_ink, Some(hover.1), Some(pressed.1)],
    );
    let [rest_ink, hover_ink, pressed_ink] = inks.unwrap_or_default();
    let hover = (hover.0, hover_ink.unwrap_or(hover.1));
    let pressed = (pressed.0, pressed_ink.unwrap_or(pressed.1));
    let [rest_size, hover_size, pressed_size] = look.size;
    let [rest_margin, hover_margin, pressed_margin] = look.margin;
    let (rest_box, hover_box, pressed_box) = (
        (rest_size, rest_margin),
        (hover_size, hover_margin),
        (pressed_size, pressed_margin),
    );
    let icon = match look.icon_size {
        Some(size) => Icon::new(icon).with_size(size),
        None => Icon::new(icon).small(),
    };
    // A pill fill is drawn on a circle of `pill_share` of the box's shorter
    // side, centred (KWin's, kde-more.md K1124), the box itself left clear
    // in that state: one layer a state, shown while the button is in it.
    let [rest_pill, hover_pill, pressed_pill] = look.pill;
    let clear = gpui::transparent_black();
    let share = look.pill_share;
    let layer = |fill: Hsla, name: &'static str| {
        div()
            .id(name)
            .debug_selector(move || name.into())
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .child(
                canvas(
                    |_, _, _| {},
                    move |bounds, _, window, _| {
                        let [width, height] =
                            [bounds.size.width, bounds.size.height].map(f32::from);
                        let side = width.min(height) * share;
                        let circle = gpui::Bounds::centered_at(
                            bounds.center(),
                            gpui::size(px(side), px(side)),
                        );
                        window.paint_quad(gpui::fill(circle, fill).corner_radii(px(side / 2.0)));
                    },
                )
                .size_full(),
            )
    };
    // A pill whose fill changes over a transition is one frame of the three
    // states, which mixes their colours.
    let faded = look.faded.as_deref().and_then(|parts| {
        let frame = PartFrame::answering("native-caption-lit", parts, homes(kind).0).ok()?;
        let layer = div().absolute().top_0().left_0().size_full();
        Some(layer.child(frame.size_full()))
    });
    let at_once = faded.is_none();
    // Hidden by its opacity, not its visibility: a hidden element registers
    // no listener, the press its `group_active` needs among them, which a
    // div registers only with a hitbox, which a `group_hover` gives it.
    let rest_lit = rest_fill.filter(|_| rest_pill && at_once).map(|fill| {
        layer(fill, "native-caption-lit-rest")
            .group_hover(id, |style| style.opacity(0.))
            .group_active(id, |style| style.opacity(0.))
    });
    let hover_lit = (hover_pill && at_once).then(|| {
        layer(hover.0, "native-caption-lit-hover")
            .opacity(0.)
            .group_hover(id, |style| style.opacity(1.))
            .group_active(id, |style| style.opacity(0.))
    });
    let pressed_lit = (pressed_pill && at_once).then(|| {
        layer(pressed.0, "native-caption-lit-pressed")
            .opacity(0.)
            .group_hover(id, |style| style.opacity(0.))
            .group_active(id, |style| style.opacity(1.))
    });
    let button = div()
        .id(id)
        .debug_selector(move || id.into())
        .group(id)
        .role(Role::Button)
        .aria_label(label)
        .relative()
        .flex()
        .flex_shrink_0()
        .justify_center()
        .items_center()
        .w(TITLE_BAR_HEIGHT)
        .h_full();
    sized(button, rest_box)
        .rounded_tl(corners.top_left)
        .rounded_tr(corners.top_right)
        .when(!rest_pill, |button| {
            button.when_some(rest_fill, |button, fill| button.bg(fill))
        })
        .when_some(rest_ink, |button, ink| button.text_color(ink))
        .hover(move |style| {
            sized(style, hover_box)
                .bg(if hover_pill { clear } else { hover.0 })
                .text_color(hover.1)
        })
        .active(move |style| {
            sized(style, pressed_box)
                .bg(if pressed_pill { clear } else { pressed.0 })
                .text_color(pressed.1)
        })
        .children(faded)
        .children(rest_lit)
        .children(hover_lit)
        .children(pressed_lit)
        .on_mouse_down(MouseButton::Left, |_, window, cx| {
            window.prevent_default();
            cx.stop_propagation();
        })
        // Press-only, as the connector's own control: a right press opens
        // no window menu, which the bar's empty room does.
        .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation())
        .on_click(move |event, window, cx| {
            cx.stop_propagation();
            match kind {
                CaptionButtonKind::Minimize => window.minimize_window(),
                CaptionButtonKind::Close => match &on_close {
                    Some(close) => close(event, window, cx),
                    None => window.remove_window(),
                },
                _ => window.zoom_window(),
            }
        })
        .children(inks.map(|_| {
            div()
                .debug_selector(move || format!("{id}-glyph"))
                .flex()
                .flex_none()
                .child(icon)
        }))
}
