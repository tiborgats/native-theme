//! The tab bar (spec §5).

use super::{
    IconRules, PartRules, TextRules, WidgetOrigin, unstated_icon, unstated_part, unstated_text,
};
use crate::layout::TabIndicatorSide;
use crate::query::{TabQuery, TabVariant};
use crate::style::{IconStyle, PartStyle, TextStyle};

/// A rule set's matcher of a [`TabVariant`]: `None` matches every variant.
type TabMatcher = Option<TabVariant>;

/// How a tab bar answers the keyboard and the pointer
/// ([`TabWidget::interaction`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// no `Default`: the type stands only in `Option` fields, where a default would be an invented value
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum TabInteraction {
    /// Qt's `QTabBar` and the `QTabWidget` that holds it, as KDE runs them
    /// (Qt 6.12.1, Breeze 6.8.4):
    ///
    /// * **The focus** is always the selected tab's, only the current tab
    ///   drawn focused (kde-more.md K231, K164). So a focused tab that is
    ///   not selected does not exist.
    /// * **Taking the focus**: the bar takes the focus by Tab and by the
    ///   application's call, never by a click, which makes the tab under it
    ///   current and leaves the focus where it was; the selected tab's focus
    ///   mark is drawn for every focus the bar takes, again when its window
    ///   is made active (K1009).
    /// * **The bar's keys**: Left and Right, with Ctrl or without, make the
    ///   previous and the next enabled tab current at once, swapped from
    ///   right to left, and stop at the ends; Home, End and every other key
    ///   do nothing (K231, K936).
    /// * **Ctrl+Tab** in a tabbed pane, from its page or its bar, makes the
    ///   next tab current and Ctrl+Shift+Tab the previous one, each going
    ///   round at the ends and passing over a disabled tab, the same from
    ///   right to left; from the page the focus goes into the new page, from
    ///   the bar it stays on the bar. Ctrl+Page Up and Ctrl+Page Down do
    ///   nothing (K936).
    /// * **The wheel** over the bar (K937): a mouse's notch (an angle of 120
    ///   eighths of a degree, up and down or sideways; Ctrl changes nothing)
    ///   makes the next tab current turned down (Qt's `angleDelta` −120) and
    ///   the previous one turned up, stopping at the ends, parts of a notch
    ///   adding up; the bar scrolls to show the tab it chose. A touchpad's
    ///   pixels sideways scroll a bar too long for its tabs by exactly those
    ///   pixels, by their own sign, the same from right to left, held at the
    ///   bar's ends, and never change the current tab; its pixels up and
    ///   down do nothing, and on a bar whose tabs fit nothing scrolls.
    /// * **A held arrow** (K975): every repeat of the held key moves the
    ///   current tab on by one, none skipped or merged, at the key repeat's
    ///   own times.
    /// * **A press** (K976): a left press makes the tab under it current at
    ///   the press, before the release, and moving the pointer onto another
    ///   tab or off the bar before the release keeps it. A middle or a right
    ///   press changes no tab.
    /// * **The scroll buttons** (K1001, a strip of 15 tabs, framed, in
    ///   document mode and alone): a press forward scrolls the next tab that
    ///   does not fit until its trailing end stands 1 before the buttons,
    ///   then one tab's width a press, the forward button disabled at the
    ///   end; a press back brings the previous tab's leading edge to 8 from
    ///   the bar's leading edge, the last step to 0. Making a tab current
    ///   scrolls it to 8 the same way. A held button repeats, as a Qt tool
    ///   button set to repeat after 300 ms every 100 ms (`autoRepeat` read
    ///   on the buttons; the times read, under load, agree), until the end.
    /// * **A drag**, where the application lets the tabs be moved
    ///   (`QTabBar::setMovable`; kde-more.md K1175, K1178 to K1180, probes
    ///   Q63 and Q64, a bar alone; K1229, probe Q70, light, both directions,
    ///   expanding or not; K1228, the same probe, light and dark): the
    ///   dragged tab, current from the
    ///   press, is drawn in its selected look at the pointer's offset over
    ///   the other tabs, a picture of it taken once when the drag starts and
    ///   kept unchanged until the release, swaps included. That picture
    ///   shows the focus line only where the bar has the focus and, at the
    ///   drag's start, the tab at the bar's left end (its first column on
    ///   screen, in either direction) is the dragged tab, or no tab stands
    ///   there (right to left with tabs that do not fill the bar); the line
    ///   in the colour it had then, a focus fade still running frozen at its
    ///   step (full where no tab stands at the left end). Else, and without
    ///   the bar's focus, no line while dragged (K1229: 88 cases, both runs;
    ///   K1175's and K1180's cases follow from it). Its slot is left
    ///   in the window's ground, no tab shape and no line; no drag preview and
    ///   no drop marker. When the dragged tab's leading edge passes a
    ///   neighbour's middle the two swap places: the neighbour slides by the
    ///   dragged tab's width into its old slot, over
    ///   [`UiTimings::tab_slide`](crate::UiTimings::tab_slide), the other
    ///   tabs still. At the release the dragged tab slides from where it was
    ///   dropped into its slot, the slide's duration times the distance over
    ///   the tab's width, the same curve; a release short of a swap slides it
    ///   back the same way. After the release, with the bar focused, the
    ///   sliding tab shows its line where the tab under the left end of its
    ///   drawn box is the current one, and fades it in when that becomes
    ///   true: a slide to the left starts over its own slot and keeps the
    ///   line throughout, a slide to the right ends there and fades the line
    ///   in at the tick the tab arrives, in either direction (K1229). That
    ///   fade is the selected tab's focus fade, the `FOCUSED` entry of the
    ///   tab's [`fades`](crate::PartStyle::fades) (kde-breeze 100 ms,
    ///   linear, from the arriving tick, under the motion setting: 0 ms
    ///   without motion; K1228: linear the only easing within 1.5 colour
    ///   steps of every fade read, 72 at the default speed and 48 four
    ///   times slower, within 1 step in dark, up to 1.5 in light; full
    ///   first seen 112 ms after the arrival frame, the 7th 16 ms tick).
    ///
    /// Not measured: the repeat under Plasma's own key repeat settings (K975
    /// read the X server's); a drag in a `QTabWidget` or in document mode,
    /// in a scrolled bar or in dark, a release past the bar's end, and a
    /// drag above scale 1.
    QTabBar,
    /// GTK 4's scrollable `GtkNotebook`, as libadwaita 1.10 runs it
    /// (gnome-black-box.md GN-81, GTK 4.24.2, left to right and right to
    /// left; the overflow's arrows are [`TabLayout::GtkNotebook`]'s scroll
    /// buttons):
    ///
    /// * **A left press on a scroll button** makes the next tab current (the
    ///   button at the trailing end) or the previous one (at the leading
    ///   end) at the press, before the release; it never goes round: at the
    ///   strip's end its button is disabled and a press on it changes no tab
    ///   (GN-81a).
    /// * **The focus**: every press on a scroll button, a disabled one
    ///   included, gives the focus to the notebook, its focused tab the
    ///   current one; the buttons themselves and the tabs never hold the
    ///   focus. After a press the focus ring is not shown (GN-81a).
    /// * **A held left button** on a scroll button repeats: the first step
    ///   at the press, the next about 500 ms later, then one tab about every
    ///   250 ms, until the strip's end, where it stops (GN-81b: the shortest
    ///   intervals 500.4 and 249.8 ms, read under load). The repeat goes on
    ///   unchanged while the pointer is off the button, the button keeps its
    ///   pressed look there, and a release, on the button or off it, changes
    ///   no tab (GN-82a to GN-82c).
    /// * **A middle press** on a scroll button changes no tab and only moves
    ///   the focus to the notebook; **a right press** makes the first tab
    ///   current (the leading button) or the last one (the trailing button)
    ///   at once (GN-81c, with the tab menu off, GTK's default).
    /// * **The wheel** over the tabs changes no tab and scrolls nothing
    ///   (GN-81d).
    /// * **The keys**, with the focus on the notebook: Left and Right make
    ///   the previous and the next tab current, swapped from right to left,
    ///   and go round at the ends; Ctrl+Page Up and Ctrl+Page Down the
    ///   previous and the next in tab order, in both directions, going round
    ///   too; Home the first tab and End the last (GN-81e). Each key moves
    ///   the current tab, not only the focus.
    ///
    /// Not measured: a press on a tab; Tab and Shift+Tab; the keys with the
    /// focus on a scroll button; the times on an idle machine; a press that
    /// starts off a button and slides onto it; a touchpad's scrolling;
    /// the wheel over the scroll buttons themselves; dark, high contrast and
    /// other scales.
    GtkNotebook,
}

/// How a tab bar lays its line and the tabs that do not fit
/// ([`TabWidget::layout`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// no `Default`: the type stands only in `Option` fields, where a default would be an invented value
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum TabLayout {
    /// Qt's `QTabBar`, alone or in the `QTabWidget` that holds it over its
    /// pages, as KDE runs it (Qt 6.12.1, Breeze 6.8.4). The line is the
    /// bottom side of the `bar`'s stroke; the connector says whether its bar
    /// stands over its pages.
    ///
    /// * **Over its pages** (a `QTabWidget`): the line lies in the row under
    ///   the tabs, and the bar is as high as its tabs and the line (kde-more.md
    ///   K249).
    ///   * **Framed** ([`TabVariant::Standard`]): the line is as thick as the
    ///     bar's stroke states, in logical pixels (K813), and the first tab
    ///     stands 1 in, the bar's padding (K814).
    ///   * **Document mode** ([`TabVariant::Document`]): the line is one
    ///     device pixel at every scale, from the bar's leading edge to its
    ///     end (K813, K814).
    /// * **Alone** (a `QTabBar` with no pages under it): the bar is as high as
    ///   its tabs, and its first tab stands at its leading edge, the bar's
    ///   padding not laid (the framed inset is the tab widget's, K814; K249:
    ///   0 at 1, 1.25 and 2). The line lies on the bar's last device row, one
    ///   device pixel at every scale in one colour, drawn before the tabs, so
    ///   an unselected tab's fill covers it, a translucent hover fill shows it
    ///   through, and the selected tab covers it; it shows beside the tabs
    ///   (K249: rows 29 at 1, 37 at 1.25, 59 at 2). Below scale 1 it is
    ///   aliased and clipped to the bar's device rows, the unselected tabs'
    ///   antialiased fills ending a thousandth of a pixel above the bar's
    ///   bottom (K440).
    /// * **The overflow**: tabs that do not fit are not elided. Two scroll
    ///   buttons ([`scroll_button`](TabWidget::scroll_button)) stand at the
    ///   bar's trailing end, the left end from right to left, the bar's full
    ///   height, the second overlapping the first by 1, opaque over the tabs
    ///   under them; the button at an end of the strip is disabled. The line's
    ///   row stays drawn under them, at 1.25 its second blended row alone
    ///   (K815, read on a framed tab widget's bar). Each button's
    ///   [`scroll_arrow`](TabWidget::scroll_arrow) points the way it scrolls,
    ///   its apex 11 from the button's left edge pointing right and 5 from it
    ///   pointing left, on the tabs' middle row, mirrored from right to left
    ///   (K815: an open chevron, a pixel-exact fit at 1.25 and 2). The same
    ///   buttons on a framed bar, in document mode and on a bar alone, both
    ///   modes (K1000): their arrow changes colour under the pointer and
    ///   pressed, their ground does not, and the bar's last row, its line,
    ///   runs on under them.
    /// * **Below scale 1, over its pages** (K1008, light and dark at 0.9 and
    ///   0.75): at 0.9 the line covers one device row, both modes; at 0.75
    ///   a framed bar's line is blended over two device rows, and in document
    ///   mode it falls outside the bar's device rows and is not drawn past
    ///   the tabs, as K440's clip gives.
    ///
    /// The dark scheme's bar alone at 1.25 and 2 (K1016): inset 0 and the
    /// line on the bar's last device row, as in the light one. Not measured:
    /// scales below 0.75, and a bar alone (with no pages under it) below 1
    /// (K1008 read a `QTabWidget`'s bar).
    QTabBar,
    /// GTK 4's `GtkNotebook` with its tabs above its pages, as libadwaita
    /// 1.10 styles it (gnome-black-box.md, the GNOME black-box rows GN-46
    /// and GN-77 to GN-80, light and dark, both directions).
    ///
    /// * **The line** is the bottom side of the `bar`'s stroke, on the bar's
    ///   last row, taking no room: the bar is as high as its tabs, and the
    ///   tabs stand over the line's row (GN-46: the bar and its tabs 37 high,
    ///   the line on the 37th row). It is drawn before the tabs, so it shows
    ///   under a tab that states no fill and beside the tabs, a translucent
    ///   hover fill and a translucent line show it through, and an opaque
    ///   indicator covers it (GN-78: the selected tab's accent line).
    /// * **The tabs' places**: as many as fit, from the bar's padding at its
    ///   leading end, [`item_gap`](TabWidget::item_gap) apart, the rest of
    ///   the bar left free at the trailing end (GN-80).
    /// * **The overflow** of GTK's scrollable notebook: tabs that do not fit
    ///   are not elided, and no menu button is shown. (A notebook that is not
    ///   scrollable shows no arrows and grows to its tabs, GN-77.) One scroll
    ///   button
    ///   ([`scroll_button`](TabWidget::scroll_button)) stands at each end of
    ///   the bar, the bar's full height, reaching 1 past the bar's end over
    ///   the frame's side line where the bar is framed; the one at the
    ///   leading end scrolls back, the one at the trailing end forward, and
    ///   the one whose end the strip has reached is disabled. Each
    ///   [`scroll_arrow`](TabWidget::scroll_arrow) points to its own end, in
    ///   both directions. Between the buttons only whole tabs show, as many
    ///   as fit at their own widths with `item_gap` between them, widened to
    ///   share what is left of the room; the first and the last shown run 1
    ///   under the buttons, and the bar's padding is not laid at an end that
    ///   has a button (GN-77's dumps: 358 between the frame's lines, buttons
    ///   32 wide, four tabs shown at text scale 1, each widened by 6 at the
    ///   strip's start and by 1, 2, 2 and 2 at its end; two at text scale 2).
    /// * **The strip's motion** (GN-81a, GN-81e, GN-81f): the strip moves
    ///   only when the new current tab was not shown, by whole tabs, as far
    ///   as puts it in the slot at the end it came in from (from tabs 3 to 6
    ///   shown, the 7th current: tabs 4 to 7); a new current tab already
    ///   shown moves nothing; the first or the last tab made current shows
    ///   the strip's first or last tabs. Each move is drawn whole in one
    ///   frame, with no animation.
    ///
    /// Not measured: a hover on a disabled button; a bar with its tabs at the
    /// side or below.
    GtkNotebook,
}

/// A tab bar and its tabs. The current tab is queried with `SELECTED`.
///
/// Every tab whose `indicator(query)` states a fill, for the tab's own state,
/// gets that line: laid over the tab's fill, as thick as the indicator states
/// (an exact height, `min_size[1]` equal to `max_size[1]`), along
/// [`indicator_side`](Self::indicator_side). The selected tab's line,
/// `indicator(SELECTED)`, is one case of it; a preset may state a line for
/// other states too (adwaita a translucent one on a hovered or pressed
/// unselected tab, gnome-black-box.md GN-78). Where the indicator states no
/// fill for a state, a tab in that state has no line.
///
/// A selected tab whose stroke has a bottom side of width 0 is open to its
/// page: the tab's fill runs on into it, the tab's side lines go down to the
/// page, and a line along the bar's or the page's edge stops at them, with
/// nothing between the two.
///
/// Every tab keeps the room of the selected tab's line: a tab's padding, at
/// rest and in every state, counts from the inner edge of
/// `tab(SELECTED)`'s stroke, side by side, each side's own width (none where
/// a side has no line), so a label does not move when its tab is chosen and
/// the tab's box is the same in every state.
///
/// The indicator states its own corners (kde-breeze the selected tab's two
/// upper ones, kde-more.md K249); where it states none they are square, not
/// the tab's. Where one is rounder than the indicator is thick, the indicator
/// is that rounded outline cut off at its thickness, not a line whose radius
/// is made smaller to fit it.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct TabWidget {
    /// Native or synthesized.
    pub origin: WidgetOrigin,
    /// The space between adjacent tabs, in logical pixels; `None` where no
    /// source states it.
    pub item_gap: Option<f32>,
    /// The edge of a tab its indicator lies along, for tabs above their
    /// pages: the selected tab's, and any other tab's whose indicator states
    /// a fill for its state; `None` where no source states it.
    pub indicator_side: Option<TabIndicatorSide>,
    /// The radius of the outward curves at the selected tab's two feet,
    /// which spread its fill into the bar's edge; `None` where the
    /// platform's selected tab does not curve out.
    pub active_outward_corner_radius: Option<f32>,
    /// How the bar lays its line, over its pages or alone, and the tabs that
    /// do not fit; `None` where no source states it (the toolkit's own).
    pub layout: Option<TabLayout>,
    /// How the bar answers the keyboard and the pointer: which keys and
    /// which turns of the wheel choose a tab, and where the focus stands;
    /// `None` where no source states it (the
    /// toolkit's own). A connector runs the stated model whatever the bar's
    /// look. Where it is `None` the connector leaves the keys to its
    /// toolkit's own tab bar (gpui-base's `Tabs` moves the focus with the
    /// arrows, going round, and Home and End, and chooses by Enter or Space;
    /// iced_aw's `TabBar` chooses at a left press and binds no key or wheel),
    /// and where its toolkit has none keeps a press choosing a tab, the
    /// application's callbacks and the toolkit's focus traversal, and binds
    /// no platform key.
    pub interaction: Option<TabInteraction>,
    pub(crate) bar: PartRules<TabMatcher>,
    pub(crate) tab: PartRules<TabMatcher>,
    pub(crate) label: TextRules<TabMatcher>,
    pub(crate) indicator: PartRules<TabMatcher>,
    pub(crate) close_button: PartRules<TabMatcher>,
    pub(crate) close_icon: IconRules<TabMatcher>,
    pub(crate) scroll_button: PartRules<TabMatcher>,
    pub(crate) scroll_arrow: IconRules<TabMatcher>,
    pub(crate) separator: PartRules<TabMatcher>,
    /// Where the preset derives a tab's padding above and below its label
    /// from the tab's height, which comes from the label's face (its font
    /// height), and the label's text line: that height and the width the
    /// padding above leaves out (the selected tab's line along its top), the
    /// padding below half of what the line leaves of the height, the padding
    /// above that less the width. A patch that changes the label's line alone
    /// derives them again, one that changes its face takes them away
    /// ([`ResolvedTheme::apply_patch`]).
    ///
    /// [`ResolvedTheme::apply_patch`]: crate::ResolvedTheme::apply_patch
    pub(crate) padding_from_height: Option<[f32; 2]>,
}

/// The parts of a tab bar for one query.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct TabParts {
    /// The strip behind the tabs.
    pub bar: PartStyle,
    /// A tab.
    pub tab: PartStyle,
    /// A tab's text.
    pub label: TextStyle,
    /// The line along a tab, drawn where it states a fill for the tab's
    /// state: the one that marks the current tab, and any other the preset
    /// states (see [`TabWidget`]).
    pub indicator: PartStyle,
    /// A tab's close button.
    pub close_button: PartStyle,
    /// The close button's icon.
    pub close_icon: IconStyle,
    /// A button that scrolls a strip of tabs that do not fit.
    pub scroll_button: PartStyle,
    /// The arrow in a scroll button.
    pub scroll_arrow: IconStyle,
    /// The line between two adjacent tabs.
    pub separator: PartStyle,
}

impl TabWidget {
    /// A tab bar of these rule sets and metrics.
    #[allow(
        clippy::too_many_arguments,
        reason = "one rule set per part of spec §5's table, and its metrics"
    )]
    pub(crate) fn new(
        origin: WidgetOrigin,
        bar: PartRules<TabMatcher>,
        tab: PartRules<TabMatcher>,
        label: TextRules<TabMatcher>,
        indicator: PartRules<TabMatcher>,
        close_button: PartRules<TabMatcher>,
        close_icon: IconRules<TabMatcher>,
        item_gap: Option<f32>,
        indicator_side: Option<TabIndicatorSide>,
        active_outward_corner_radius: Option<f32>,
    ) -> Self {
        Self {
            origin,
            item_gap,
            indicator_side,
            active_outward_corner_radius,
            layout: None,
            interaction: None,
            bar,
            tab,
            label,
            indicator,
            close_button,
            close_icon,
            scroll_button: unstated_part(),
            scroll_arrow: unstated_icon(),
            separator: unstated_part(),
            padding_from_height: None,
        }
    }

    /// A tab bar that states nothing: every part's base style empty, no
    /// rule, no metric.
    pub(crate) fn unstated(origin: WidgetOrigin) -> Self {
        Self::new(
            origin,
            unstated_part(),
            unstated_part(),
            unstated_text(),
            unstated_part(),
            unstated_part(),
            unstated_icon(),
            None,
            None,
            None,
        )
    }

    /// Whether the tab bar is the platform's own control.
    #[must_use]
    pub fn is_native(&self) -> bool {
        self.origin == WidgetOrigin::Native
    }

    /// The strip's style for `query`.
    #[must_use]
    pub fn bar(&self, query: impl Into<TabQuery>) -> PartStyle {
        self.bar.eval(&query.into())
    }

    /// A tab's style for `query`. Its margin is paint alone: the distance of
    /// its drawn box, fill, line and corners, from the sides of the place the
    /// tab takes in the bar, below zero where the box reaches over its
    /// neighbours; the place, the label and the close button do not move with
    /// it.
    #[must_use]
    pub fn tab(&self, query: impl Into<TabQuery>) -> PartStyle {
        self.tab.eval(&query.into())
    }

    /// A tab's text style for `query`.
    #[must_use]
    pub fn label(&self, query: impl Into<TabQuery>) -> TextStyle {
        self.label.eval(&query.into())
    }

    /// The indicator's style for `query`: its colour is the `fill`. A tab in
    /// any state whose indicator states a fill gets the line ([`TabWidget`]).
    #[must_use]
    pub fn indicator(&self, query: impl Into<TabQuery>) -> PartStyle {
        self.indicator.eval(&query.into())
    }

    /// The close button's style for `query`.
    #[must_use]
    pub fn close_button(&self, query: impl Into<TabQuery>) -> PartStyle {
        self.close_button.eval(&query.into())
    }

    /// The close icon's style for `query`.
    #[must_use]
    pub fn close_icon(&self, query: impl Into<TabQuery>) -> IconStyle {
        self.close_icon.eval(&query.into())
    }

    /// The style for `query` of a scroll button, one of the two scroll
    /// buttons [`TabLayout`] places for a strip of tabs that do not fit: its box
    /// (`min_size[0]` and `max_size[0]` its width) and its fill; its height
    /// is the bar's. The button at an end of the strip is asked with
    /// `DISABLED`.
    #[must_use]
    pub fn scroll_button(&self, query: impl Into<TabQuery>) -> PartStyle {
        self.scroll_button.eval(&query.into())
    }

    /// The style for `query` of the arrow in a scroll button, asked with the
    /// button's flags.
    #[must_use]
    pub fn scroll_arrow(&self, query: impl Into<TabQuery>) -> IconStyle {
        self.scroll_arrow.eval(&query.into())
    }

    /// The style for `query` of the line on the boundary between two adjacent
    /// tabs: its colour is the `fill`, its width along the bar `min_size[0]`,
    /// its `margin` the room above and below it within the tabs' height. It
    /// takes no room from the tabs. It is asked once for each boundary, with
    /// the union of both neighbours' `SELECTED` and `HOVER` flags and with
    /// no other flag of theirs, so a rule for either hides the lines on both
    /// sides of that tab; `DISABLED` where the whole bar is. Where it states
    /// no fill, or one of no alpha, no line is drawn.
    #[must_use]
    pub fn separator(&self, query: impl Into<TabQuery>) -> PartStyle {
        self.separator.eval(&query.into())
    }

    /// Every part's style for `query`.
    #[must_use]
    pub fn parts(&self, query: impl Into<TabQuery>) -> TabParts {
        let query = query.into();
        TabParts {
            bar: self.bar.eval(&query),
            tab: self.tab.eval(&query),
            label: self.label.eval(&query),
            indicator: self.indicator.eval(&query),
            close_button: self.close_button.eval(&query),
            close_icon: self.close_icon.eval(&query),
            scroll_button: self.scroll_button.eval(&query),
            scroll_arrow: self.scroll_arrow.eval(&query),
            separator: self.separator.eval(&query),
        }
    }

    /// The dead rules of each rule set, named `tab.<part>`.
    #[cfg(test)]
    pub(crate) fn dead_rules(&self) -> Vec<(&'static str, Vec<usize>)> {
        vec![
            ("tab.bar", self.bar.dead_rules()),
            ("tab.tab", self.tab.dead_rules()),
            ("tab.label", self.label.dead_rules()),
            ("tab.indicator", self.indicator.dead_rules()),
            ("tab.close_button", self.close_button.dead_rules()),
            ("tab.close_icon", self.close_icon.dead_rules()),
            ("tab.scroll_button", self.scroll_button.dead_rules()),
            ("tab.scroll_arrow", self.scroll_arrow.dead_rules()),
            ("tab.separator", self.separator.dead_rules()),
        ]
    }
}
