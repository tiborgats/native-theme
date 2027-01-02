//! The toolbar (spec §5).

use super::{
    IconRules, PartRules, TextRules, WidgetOrigin, unstated_icon, unstated_part, unstated_text,
};
use crate::geometry::Stroke;
use crate::layout::WholePixelCentring;
use crate::query::StyleQuery;
use crate::style::{IconStyle, PartStyle, TextStyle};

/// What gives a tool bar's button the keyboard focus
/// ([`ToolbarWidget::button_focus`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// no `Default`: the type stands only in `Option` fields, where a default would be an invented value
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum ToolbarButtonFocus {
    /// Nothing: the button is no Tab stop, and a press leaves the focus
    /// where it is (KDE's Qt Widgets, kde-more.md K140).
    Never,
    /// The Tab key alone: the button is a Tab stop, and a press leaves the
    /// focus where it is (Windows, windows-rows.md W-67).
    Tab,
    /// The Tab key and a press of the pointer (GNOME, gnome-rows.md
    /// GN-83.18).
    TabAndClick,
}

/// How a tool bar lays its handle, the items that do not fit and a button's
/// menu arrow ([`ToolbarWidget::layout`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// no `Default`: the type stands only in `Option` fields, where a default would be an invented value
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum ToolbarLayout {
    /// Qt's `QToolBar` and its `QToolButton`s, as KDE runs them (Qt 6.12.1,
    /// Breeze 6.8.4; kde-more.md K821, probe Q37, light and dark, scale 1):
    ///
    /// * **The handle**: a movable bar shows
    ///   [`handle`](ToolbarWidget::handle) at its leading end and its items
    ///   after it.
    /// * **The overflow**: where the items do not fit,
    ///   [`extension_button`](ToolbarWidget::extension_button) stands at the
    ///   bar's trailing end. Its
    ///   [`extension_arrow`](ToolbarWidget::extension_arrow) is the style's
    ///   own horizontal extension icon, not a theme icon, drawn at the bar's
    ///   icon size at 3 from the button's leading edge and 6 from its top: a
    ///   chevron about 2 thick toward the trailing side, mirrored from right
    ///   to left (K1016, light and dark at 1, 1.25 and 2). In a main
    ///   window a press checks the button and the bar grows to a second row
    ///   holding the items that did not fit, and a second press takes it
    ///   back; on a bar alone a press opens a menu of those items, the button
    ///   not checked (K1002).
    /// * **A menu button**: the application's popup mode decides (Qt's
    ///   `QToolButton::popupMode`, the application's data): a menu-button
    ///   popup widens the button by
    ///   [`menu_arrow_room`](ToolbarWidget::menu_arrow_room), a delayed popup
    ///   draws a small arrow inside the button at its bottom right, an
    ///   instant popup and none draw no arrow. Measured (K1003, K1004, light
    ///   and dark at 1, light at 2, the same logical points at 2): a delayed
    ///   popup's arrow is an open chevron 4 wide and 2 deep pointing down, its
    ///   apex 6.5 from the button's right edge and 4.5 from its bottom; a
    ///   menu-button popup's is one 9 wide and 4.5 deep, its apex 10 from the
    ///   right edge and 3 below the middle, beside a line at 18.5 from the
    ///   right edge, in the hover line's colour hovered and pressed. Both are
    ///   drawn with a pen of 1.001, square caps, mitred, in a tool bar
    ///   #3f4245 / #dcdddd, disabled #9ea1a3 / #636568, which neither the
    ///   hover nor a press changes. The whole button shows the hover, wherever the pointer is
    ///   on it; a press on its arrow part opens the menu directly below the
    ///   button, from its left edge, the button not drawn pressed, and a press
    ///   on its main part draws the whole button pressed.
    /// * **A delayed popup** opens 600 ms after the press, on a coarse timer,
    ///   which fires within 5 % of its interval. Derived, not read: no
    ///   document states the 600; the 100 openings read (K1032, probe Q46,
    ///   offscreen and on Xvfb) lie from 573.1 to 653.9 ms (median 600.7, the
    ///   commonest 633), in two clusters whose edges, 573 and 633, are 600
    ///   less and more 5 % and a few ms of latency, the window Qt's
    ///   documentation of `Qt::TimerType` gives coarse timers, and no other
    ///   time fits that window.
    ///
    /// Not measured: the arrows' colour in a background window.
    QToolBar,
}

/// A toolbar and its buttons. The bar's least height is `bar.min_size[1]`.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ToolbarWidget {
    /// Native or synthesized.
    pub origin: WidgetOrigin,
    /// The space between adjacent items, in logical pixels; `None` where no
    /// source states it.
    pub item_gap: Option<f32>,
    /// What gives a button the keyboard focus; `None` where no source states
    /// it.
    pub button_focus: Option<ToolbarButtonFocus>,
    /// The room a button keeps beside its label, in advances of its label
    /// font's space, each rounded to a whole pixel, halves up: the label
    /// takes its width and this room, alone, beside the button's icon or
    /// under it, and a text-only button's content is that, inside the
    /// button's padding, line and margin. Under KDE the label's width is its
    /// natural width (`fonts::qt_natural_width`) and the space's advance
    /// `fonts::qt_space_advance` (feature `text-width`), Qt's measure, which
    /// [`Typography::text_metrics`](crate::Typography::text_metrics) states:
    /// this field states the room alone, and a connector measures by Qt's
    /// rule where that one is stated, by its toolkit's own measure elsewhere
    /// and where it has no reading of the face. `None` where no source
    /// states it (the label's width alone).
    pub button_label_spaces: Option<f32>,
    /// How an item lower than its row is put on whole logical pixels in the
    /// row where the spare room is odd; `None` where no source states it
    /// (the toolkit's own). Under KDE (`OddPixelBelow`): a text-only button
    /// beside a higher icon button keeps its own height, centred in the row,
    /// not stretched, the odd spare pixel below it: at 9 pt the text buttons,
    /// 29 high, at y 8 in the row of 34 from y 6, at 11 pt, 33, at y 6; at
    /// 13.5 pt the icon button at y 7 in the row of 37 (kde-more.md K266, at
    /// scales 1 and 2, light). Not measured: fractional scales.
    pub item_centring: Option<WholePixelCentring>,
    /// How the bar lays its handle, the items that do not fit and a
    /// button's menu arrow; `None` where no source states it (the toolkit's
    /// own).
    pub layout: Option<ToolbarLayout>,
    /// The width a button whose menu opens from a part of its own (a
    /// menu-button popup) adds for that part and its arrow, in logical
    /// pixels; `None` where no source states it.
    pub menu_arrow_room: Option<f32>,
    /// The width of a button that holds an image alone, no text and no menu
    /// arrow, in logical pixels, as the button's `min_size` counts its
    /// height: the image stands in its middle, and the left and right padding
    /// of [`button`](Self::button), the room beside a title, does not count.
    /// No less than the image asks: one wider than this inside the button's
    /// line widens the button. `None` where no source states it, or where the
    /// padding holds round an image too: the image and the button's padding.
    /// Read on macOS (measured/macos-rows.md MAC-57.16, MAC-60.59): 36 on 27,
    /// a circle, where a title has 12 on either side; 40 on 15, read round
    /// one image, 17 wide, so whether another one keeps the 40 is not known;
    /// on 26 36 at least, and the image with the title's 8 on either side
    /// where that is wider (MAC-63.4).
    pub image_button_width: Option<f32>,
    /// Whether a button in the bar that shows a text and no icon is drawn as
    /// a push button (`true`): [`ButtonWidget::body`](crate::ButtonWidget::body)'s
    /// and [`ButtonWidget::label`](crate::ButtonWidget::label)'s look,
    /// padding and least size in every state, not [`button`](Self::button)'s;
    /// or as the bar's own [`button`](Self::button) like every other item
    /// (`false`). Under adwaita (`true`): GTK keeps a text button's fill in a
    /// toolbar, 66 x 34 round a label 32 x 24, at 17 from its sides and 5
    /// from its top, a push button's padding, where an image button is flat
    /// (gnome-black-box.md GN-51). `None` where no source states it (the
    /// toolkit's own; [`button`](Self::button) where the connector draws the
    /// bar's buttons itself).
    pub text_button_as_push_button: Option<bool>,
    /// The line of a button in the bar that shows a text, at rest and in
    /// every state for which [`button`](Self::button) states no line of its
    /// own (its `stated` holds no stroke: one stated as none takes this one
    /// away); a button with an image alone has `button`'s alone. `None` where
    /// no source states it: the two have the same line.
    pub text_button_stroke: Option<Stroke>,
    pub(crate) bar: PartRules,
    pub(crate) button: PartRules,
    pub(crate) button_label: TextRules,
    pub(crate) button_icon: IconRules,
    pub(crate) separator: PartRules,
    pub(crate) handle: PartRules,
    pub(crate) extension_button: PartRules,
    pub(crate) extension_arrow: IconRules,
}

/// The parts of a toolbar for one query.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ToolbarParts {
    /// The bar.
    pub bar: PartStyle,
    /// A button.
    pub button: PartStyle,
    /// A button's text.
    pub button_label: TextStyle,
    /// A button's icon.
    pub button_icon: IconStyle,
    /// The line between groups of items.
    pub separator: PartStyle,
    /// A movable bar's handle.
    pub handle: PartStyle,
    /// The button that holds the items that do not fit.
    pub extension_button: PartStyle,
    /// The extension button's arrow.
    pub extension_arrow: IconStyle,
}

impl ToolbarWidget {
    /// A toolbar of these rule sets and metrics.
    pub(crate) fn new(
        origin: WidgetOrigin,
        bar: PartRules,
        button: PartRules,
        button_label: TextRules,
        button_icon: IconRules,
        separator: PartRules,
        item_gap: Option<f32>,
    ) -> Self {
        Self {
            origin,
            item_gap,
            button_focus: None,
            button_label_spaces: None,
            item_centring: None,
            layout: None,
            menu_arrow_room: None,
            image_button_width: None,
            text_button_as_push_button: None,
            text_button_stroke: None,
            bar,
            button,
            button_label,
            button_icon,
            separator,
            handle: unstated_part(),
            extension_button: unstated_part(),
            extension_arrow: unstated_icon(),
        }
    }

    /// A toolbar that states nothing: every part's base style empty, no
    /// rule, no metric.
    pub(crate) fn unstated(origin: WidgetOrigin) -> Self {
        Self::new(
            origin,
            unstated_part(),
            unstated_part(),
            unstated_text(),
            unstated_icon(),
            unstated_part(),
            None,
        )
    }

    /// Whether the toolbar is the platform's own control.
    #[must_use]
    pub fn is_native(&self) -> bool {
        self.origin == WidgetOrigin::Native
    }

    /// The bar's style for `query`. A fill stated as none: the bar paints
    /// nothing and its ground shows (under
    /// [`ToolsAreaPlacement::QtMainWindow`](crate::ToolsAreaPlacement::QtMainWindow),
    /// the window's tools area at the top, the window's fill elsewhere).
    #[must_use]
    pub fn bar(&self, query: impl Into<StyleQuery>) -> PartStyle {
        self.bar.eval(&query.into())
    }

    /// A button's style for `query`. A button as wide as it is high whose
    /// corners reach half its side is a circle, whatever
    /// [`curve`](crate::Corners::curve) they state (macOS 27's button with an
    /// image alone, macos-rows.md MAC-57.16): the continuous curve, cut at
    /// half the height, is not one in a square.
    #[must_use]
    pub fn button(&self, query: impl Into<StyleQuery>) -> PartStyle {
        self.button.eval(&query.into())
    }

    /// A button's text style for `query`.
    #[must_use]
    pub fn button_label(&self, query: impl Into<StyleQuery>) -> TextStyle {
        self.button_label.eval(&query.into())
    }

    /// A button icon's style for `query`.
    #[must_use]
    pub fn button_icon(&self, query: impl Into<StyleQuery>) -> IconStyle {
        self.button_icon.eval(&query.into())
    }

    /// The separator's style for `query`: its colour is the `fill`, the
    /// line's width `min_size[0]` where stated, its `margin` the room round
    /// the line; it is as high as the bar's items less that margin. In a
    /// disabled bar it is asked with `DISABLED`.
    #[must_use]
    pub fn separator(&self, query: impl Into<StyleQuery>) -> PartStyle {
        self.separator.eval(&query.into())
    }

    /// The style for `query` of a movable bar's handle
    /// ([`ToolbarLayout`]): its box, `min_size[0]` and `max_size[0]` its
    /// width, as high as the bar's items; its `margin` the room on its left
    /// and on its right, its two lines the leading and trailing sides of its
    /// `stroke`.
    #[must_use]
    pub fn handle(&self, query: impl Into<StyleQuery>) -> PartStyle {
        self.handle.eval(&query.into())
    }

    /// The style for `query` of the button that holds the items that do not
    /// fit ([`ToolbarLayout`]): its box, `min_size[0]` and `max_size[0]` its
    /// width, as high as the bar's items.
    #[must_use]
    pub fn extension_button(&self, query: impl Into<StyleQuery>) -> PartStyle {
        self.extension_button.eval(&query.into())
    }

    /// The style for `query` of the extension button's arrow, asked with the
    /// button's flags.
    #[must_use]
    pub fn extension_arrow(&self, query: impl Into<StyleQuery>) -> IconStyle {
        self.extension_arrow.eval(&query.into())
    }

    /// Every part's style for `query`.
    #[must_use]
    pub fn parts(&self, query: impl Into<StyleQuery>) -> ToolbarParts {
        let query = query.into();
        ToolbarParts {
            bar: self.bar.eval(&query),
            button: self.button.eval(&query),
            button_label: self.button_label.eval(&query),
            button_icon: self.button_icon.eval(&query),
            separator: self.separator.eval(&query),
            handle: self.handle.eval(&query),
            extension_button: self.extension_button.eval(&query),
            extension_arrow: self.extension_arrow.eval(&query),
        }
    }

    /// The dead rules of each rule set, named `toolbar.<part>`.
    #[cfg(test)]
    pub(crate) fn dead_rules(&self) -> Vec<(&'static str, Vec<usize>)> {
        vec![
            ("toolbar.bar", self.bar.dead_rules()),
            ("toolbar.button", self.button.dead_rules()),
            ("toolbar.button_label", self.button_label.dead_rules()),
            ("toolbar.button_icon", self.button_icon.dead_rules()),
            ("toolbar.separator", self.separator.dead_rules()),
            ("toolbar.handle", self.handle.dead_rules()),
            (
                "toolbar.extension_button",
                self.extension_button.dead_rules(),
            ),
            ("toolbar.extension_arrow", self.extension_arrow.dead_rules()),
        ]
    }
}
