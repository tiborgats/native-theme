//! The `iced_aw` style functions' cores: [`crate::styles::aw`] reads
//! each one's values from the theme into its source struct, and these build
//! the style function from it.
//!
//! Requires the `iced_aw` feature.

use super::{Line, in_state, painted};
use crate::opacity::{current, ink};
use iced_aw::style::Status;
use iced_core::border::Radius;
use iced_core::theme::Theme;
use iced_core::{Background, Border, Color, Shadow};
use iced_widget::container;

// Each function imports its own `Style` locally: every `iced_aw` style
// module names its struct `Style`.

/// What the card's style reads from the theme: the card's fill, the text
/// on it and its outline. Each outline value `None` is one the theme leaves
/// unstated, `iced_aw`'s own then (`card::primary`; spec §10, rule 0).
#[derive(Clone, Copy, Debug)]
pub(crate) struct CardSource {
    /// The fill and the text on it: each `None` where the theme leaves it
    /// unstated, `iced_aw`'s own card's (spec §10, rule 0).
    pub background: Option<Color>,
    pub label: Option<Color>,
    /// The outline's stroke, laid over the card's fill; `None` with a
    /// stated `width` is no line.
    pub line: Option<Line>,
    pub width: Option<f32>,
    pub radius: Option<f32>,
}

/// [`crate::styles::aw::card`] of what it reads.
pub(crate) fn card_from(
    c: &CardSource,
) -> impl Fn(&Theme, Status) -> iced_aw::style::card::Style + Clone + use<> {
    use iced_aw::style::card::Style;

    let panel = c.background;
    let label = c.label;
    let line = c.line;
    let width = c.width;
    let radius = c.radius;

    // The sections show the card's own fill through them, under its border.
    let section = Background::Color(Color::TRANSPARENT);

    move |theme, status| {
        let iced = iced_aw::style::card::primary(theme, status);
        let background = panel.map_or(iced.background, Background::Color);
        let label = |own: Color| label.unwrap_or(own);
        Style {
            background,
            border_radius: radius.unwrap_or(iced.border_radius),
            border_width: width.unwrap_or(iced.border_width),
            border_color: line.map_or(iced.border_color, |line| {
                line.over(painted(Some(background)))
            }),
            head_background: section,
            head_text_color: label(iced.head_text_color),
            body_background: section,
            body_text_color: label(iced.body_text_color),
            foot_background: section,
            foot_text_color: label(iced.foot_text_color),
            close_color: label(iced.close_color),
        }
    }
}

/// What the menu bar's style reads from the theme. Each value `None` is one
/// the theme leaves unstated, `iced_aw`'s own then (`menu_bar::primary`;
/// spec §10, rule 0, and §2, `from_state`, for the hovered item).
#[derive(Clone, Copy, Debug)]
pub(crate) struct MenuSource {
    /// The bar's and the menu panel's fills: each `None` where the theme
    /// leaves it unstated, `iced_aw`'s own (spec §10, rule 0).
    pub bar: Option<Color>,
    pub panel: Option<Color>,
    /// The highlight under the item the pointer is on.
    pub highlight: Option<Color>,
    /// The open menu's frame: its stroke, laid over the panel (`None` with
    /// a stated `frame_width` is no line), its width and its radius.
    pub frame_line: Option<Line>,
    pub frame_width: Option<f32>,
    pub frame_radius: Option<f32>,
    /// The open menu's shadow.
    pub shadow: Option<Shadow>,
    /// The outline of the item under the pointer, laid over the highlight,
    /// and its width; with no line, `iced_aw`'s own outline.
    pub hover_line: Option<Line>,
    pub hover_width: Option<f32>,
    /// The radius of that outline.
    pub item_radius: Option<f32>,
}

/// [`crate::styles::aw::menu`] of what it reads.
pub(crate) fn menu_from(
    m: &MenuSource,
) -> impl Fn(&Theme, Status) -> iced_aw::style::menu_bar::Style + Clone + use<> {
    use iced_aw::style::menu_bar::Style;

    let m = *m;

    move |theme, status| {
        let iced = iced_aw::style::menu_bar::primary(theme, status);
        let panel = m.panel.map_or(iced.menu_background, Background::Color);
        // The item under the pointer against one at rest, which shows the
        // panel ([`in_state`]).
        let path = in_state(
            m.highlight.map(Background::Color),
            panel,
            (iced.menu_background, iced.path),
        );
        let path_fill = match path {
            Background::Color(color) => color,
            Background::Gradient(_) => Color::TRANSPARENT,
        };
        Style {
            bar_background: m.bar.map_or(iced.bar_background, Background::Color),
            bar_border: Border::default(),
            bar_shadow: iced.bar_shadow,
            menu_background: panel,
            menu_border: Border {
                color: m.frame_line.map_or(iced.menu_border.color, |line| {
                    line.over(painted(Some(panel)))
                }),
                width: m.frame_width.unwrap_or(iced.menu_border.width),
                radius: m.frame_radius.map_or(iced.menu_border.radius, Radius::new),
            },
            menu_shadow: m.shadow.unwrap_or(iced.menu_shadow),
            path,
            path_border: match m.hover_line {
                Some(line) => Border {
                    color: line.over(path_fill),
                    width: m.hover_width.unwrap_or(iced.path_border.width),
                    radius: m.item_radius.map_or(iced.path_border.radius, Radius::new),
                },
                None => iced.path_border,
            },
        }
    }
}

/// What the tab bar's style reads from the theme. A hovered fill or label
/// `None` is one the theme states nothing for, `iced_aw`'s own then (spec
/// §2, `from_state`); an outline value `None` one it leaves unstated,
/// `iced_aw`'s own then (spec §10, rule 0).
#[derive(Clone, Copy, Debug)]
pub(crate) struct TabBarSource {
    /// The strip, a tab not selected and the selected tab, each its fill
    /// and label: each `None` where the theme leaves it unstated,
    /// `iced_aw`'s own in the status (spec §10, rule 0).
    pub bar_background: Option<Color>,
    pub background: Option<Color>,
    pub active_background: Option<Color>,
    pub hover_background: Option<Color>,
    pub label: Option<Color>,
    pub active_label: Option<Color>,
    pub hover_label: Option<Color>,
    /// The selected tab's outline: its stroke, laid over the selected
    /// tab's fill (`None` with a stated `width` is no line), its width and
    /// its radius.
    pub line: Option<Line>,
    pub width: Option<f32>,
    pub radius: Option<f32>,
    /// A tab not selected: its stroke, laid over the fill it paints, and
    /// its width, as the selected tab's; with no stroke and a width, the
    /// selected tab's colour, which no width shows.
    pub idle_line: Option<Line>,
    pub idle_width: Option<f32>,
}

/// [`crate::styles::aw::tab_bar`] of what it reads.
pub(crate) fn tab_bar_from(
    t: &TabBarSource,
) -> impl Fn(&Theme, Status) -> iced_aw::style::tab_bar::Style + Clone + use<> {
    use iced_aw::style::tab_bar::Style;

    let strip = t.bar_background;
    let idle = t.background;
    let selected = t.active_background;
    let hovered = t.hover_background;

    let label = t.label;
    let selected_label = t.active_label;
    let hovered_label = t.hover_label;

    let line = t.line;
    let border_width = t.width;
    let selected_radius = t.radius.map(|r| Radius::new(0.0).top(r));
    let idle_line = t.idle_line;
    let idle_width = t.idle_width;

    move |theme, status| {
        let iced = iced_aw::style::tab_bar::primary(theme, status);
        // A tab at rest, which `iced_aw` styles as `Disabled`, and the
        // selected tab, `Active` (iced_aw 0.14.1 src/widget/tab_bar.rs, fn
        // draw): each fill and label the theme leaves unstated is
        // `iced_aw`'s own in that status (spec §10, rule 0).
        let rest = iced_aw::style::tab_bar::primary(theme, Status::Disabled);
        let active = iced_aw::style::tab_bar::primary(theme, Status::Active);
        let idle_fill = idle.map_or(rest.tab_label_background, Background::Color);
        let selected_fill = selected.map_or(active.tab_label_background, Background::Color);
        let (fill, text, icon) = match status {
            Status::Active => (
                selected_fill,
                selected_label.unwrap_or(active.text_color),
                selected_label.unwrap_or(active.icon_color),
            ),
            // A hovered tab against one at rest, each value the theme
            // states nothing for as [`in_state`] gives it.
            Status::Hovered => (
                in_state(
                    hovered.map(Background::Color),
                    idle_fill,
                    (rest.tab_label_background, iced.tab_label_background),
                ),
                in_state(
                    hovered_label,
                    label.unwrap_or(rest.text_color),
                    (rest.text_color, iced.text_color),
                ),
                in_state(
                    hovered_label,
                    label.unwrap_or(rest.icon_color),
                    (rest.icon_color, iced.icon_color),
                ),
            ),
            Status::Disabled => (
                idle_fill,
                label.unwrap_or(rest.text_color),
                label.unwrap_or(rest.icon_color),
            ),
            Status::Pressed | Status::Focused | Status::Selected => {
                (iced.tab_label_background, iced.text_color, iced.icon_color)
            }
        };
        let selected_color = line.map_or(iced.tab_label_border_color, |line| {
            line.over(painted(Some(selected_fill)))
        });
        // A tab not selected: its own outline where the theme states one,
        // none where it states none, `iced_aw`'s own where it states
        // nothing (spec §10, rule 0).
        let (width, radius, color) = match status {
            Status::Active => (
                border_width.unwrap_or(iced.tab_label_border_width),
                selected_radius.unwrap_or(iced.tab_border_radius),
                selected_color,
            ),
            _ => (
                idle_width.unwrap_or(iced.tab_label_border_width),
                Radius::new(0.0),
                match (idle_line, idle_width) {
                    (Some(line), _) if line.drawn => line.over(painted(Some(fill))),
                    (_, Some(_)) => selected_color,
                    (_, None) => iced.tab_label_border_color,
                },
            ),
        };
        Style {
            background: strip.map(Background::Color).or(iced.background),
            border_color: iced.border_color,
            border_width: iced.border_width,
            tab_border_radius: radius,
            tab_label_background: fill,
            tab_label_border_color: color,
            tab_label_border_width: width,
            icon_color: icon,
            icon_background: iced.icon_background,
            icon_border_radius: iced.icon_border_radius,
            text_color: text,
        }
    }
}

/// What the sidebar's and the selection list's styles read from the theme:
/// the panel, its rows at rest, selected, hovered and disabled, and its
/// outline. A hovered fill or label `None` is one the theme states nothing
/// for, `iced_aw`'s own then (spec §2, `from_state`); an outline value
/// `None` one it leaves unstated, `iced_aw`'s own then (spec §10, rule 0).
#[derive(Clone, Copy, Debug)]
pub(crate) struct ListSource {
    /// The panel's and the selected row's fills and labels, and a disabled
    /// row's label: each `None` where the theme leaves it unstated,
    /// `iced_aw`'s own in the status (spec §10, rule 0).
    pub background: Option<Color>,
    pub selection_background: Option<Color>,
    pub hover_background: Option<Color>,
    pub label: Option<Color>,
    pub selection_label: Option<Color>,
    pub hover_label: Option<Color>,
    /// A disabled row's label, faded already.
    pub disabled_label: Option<Color>,
    /// The outline's stroke, laid over the panel (`None` with a stated
    /// `width` is no line), and its width.
    pub line: Option<Line>,
    pub width: Option<f32>,
}

/// [`crate::styles::aw::sidebar`] of what it reads (the disabled label
/// unread).
pub(crate) fn sidebar_from(
    s: &ListSource,
) -> impl Fn(&Theme, Status) -> iced_aw::style::sidebar::Style + Clone + use<> {
    use iced_aw::style::sidebar::Style;

    let panel = s.background;
    let selected = s.selection_background;
    let hovered = s.hover_background;

    let label = s.label;
    let selected_label = s.selection_label;
    let hovered_label = s.hover_label;

    let line = s.line;
    let border_width = s.width;

    move |theme, status| {
        let iced = iced_aw::style::sidebar::primary(theme, status);
        // An item at rest, which `iced_aw` styles as `Disabled`, as a tab:
        // a fill or a label the theme leaves unstated is `iced_aw`'s own in
        // the status (spec §10, rule 0).
        let rest = iced_aw::style::sidebar::primary(theme, Status::Disabled);
        let idle = panel.map_or(rest.tab_label_background, Background::Color);
        let (fill, text) = match status {
            Status::Active => (
                selected.map_or(iced.tab_label_background, Background::Color),
                selected_label.unwrap_or(iced.text_color),
            ),
            // A hovered item against one at rest ([`in_state`]).
            Status::Hovered => (
                in_state(
                    hovered.map(Background::Color),
                    idle,
                    (rest.tab_label_background, iced.tab_label_background),
                ),
                in_state(
                    hovered_label,
                    label.unwrap_or(rest.text_color),
                    (rest.text_color, iced.text_color),
                ),
            ),
            Status::Disabled => (idle, label.unwrap_or(iced.text_color)),
            Status::Pressed | Status::Focused | Status::Selected => {
                (iced.tab_label_background, iced.text_color)
            }
        };
        let icon = match status {
            Status::Active => selected_label.unwrap_or(iced.icon_color),
            Status::Hovered => in_state(
                hovered_label,
                label.unwrap_or(rest.icon_color),
                (rest.icon_color, iced.icon_color),
            ),
            Status::Disabled => label.unwrap_or(iced.icon_color),
            Status::Pressed | Status::Focused | Status::Selected => iced.icon_color,
        };
        let background = panel.map(Background::Color).or(iced.background);
        Style {
            background,
            border_color: line.map_or(iced.border_color, |line| {
                Some(line.over(painted(background)))
            }),
            border_width: border_width.unwrap_or(iced.border_width),
            tab_label_background: fill,
            tab_label_border_color: iced.tab_label_border_color,
            tab_label_border_width: iced.tab_label_border_width,
            icon_color: icon,
            icon_background: iced.icon_background,
            icon_border_radius: iced.icon_border_radius,
            text_color: text,
        }
    }
}

/// [`crate::styles::aw::selection_list`] of what it reads.
pub(crate) fn selection_list_from(
    l: &ListSource,
) -> impl Fn(&Theme, Status) -> iced_aw::style::selection_list::Style + Clone + use<> {
    use iced_aw::style::selection_list::Style;

    let panel = l.background;
    let selected = l.selection_background;
    let hovered = l.hover_background;

    let label = l.label;
    let selected_label = l.selection_label;
    let hovered_label = l.hover_label;
    let disabled_label = l.disabled_label;

    let line = l.line;
    let border_width = l.width;

    move |theme, status| {
        let iced = iced_aw::style::selection_list::primary(theme, status);
        // The list and a row at rest, `Active`: a fill or a label the theme
        // leaves unstated is `iced_aw`'s own in the status (spec §10, rule
        // 0).
        let rest = iced_aw::style::selection_list::primary(theme, Status::Active);
        let list = panel.map_or(rest.background, Background::Color);
        let (fill, text) = match status {
            Status::Active => (list, label.unwrap_or(iced.text_color)),
            // A hovered row against one at rest ([`in_state`]).
            Status::Hovered => (
                in_state(
                    hovered.map(Background::Color),
                    list,
                    (rest.background, iced.background),
                ),
                in_state(
                    hovered_label,
                    label.unwrap_or(rest.text_color),
                    (rest.text_color, iced.text_color),
                ),
            ),
            Status::Selected => (
                selected.map_or(iced.background, Background::Color),
                selected_label.unwrap_or(iced.text_color),
            ),
            Status::Disabled => (
                panel.map_or(iced.background, Background::Color),
                disabled_label.unwrap_or(iced.text_color),
            ),
            Status::Pressed | Status::Focused => (iced.background, iced.text_color),
        };
        Style {
            text_color: text,
            background: fill,
            border_width: border_width.unwrap_or(iced.border_width),
            border_color: line.map_or(iced.border_color, |line| line.over(painted(Some(list)))),
        }
    }
}

/// A fill, the line round it and its corners: each `None` where the theme
/// leaves it unstated, `iced_aw`'s own then (spec §10, rule 0).
#[derive(Clone, Copy, Debug)]
pub(crate) struct BoxSource {
    pub background: Option<Color>,
    /// The stroke, laid over the fill; `None` with a stated `width` is no
    /// line.
    pub line: Option<Line>,
    pub width: Option<f32>,
    pub radius: Option<f32>,
}

impl BoxSource {
    /// The fill, the line's colour and width and the radius, each of `iced`,
    /// the widget's own, where it is unstated.
    pub(crate) fn or(&self, iced: (Background, Color, f32, f32)) -> (Background, Color, f32, f32) {
        let (background, color, width, radius) = iced;
        let background = self.background.map_or(background, Background::Color);
        (
            background,
            self.line
                .map_or(color, |line| line.over(painted(Some(background)))),
            self.width.unwrap_or(width),
            self.radius.unwrap_or(radius),
        )
    }
}

/// [`crate::styles::aw::badge`] of what it reads: the badge's box and its
/// label's colour, over `iced`, `iced_aw`'s style of the badge's kind, under
/// the pointer as at rest: its `success` and `danger` take the primary
/// colour there, and the kind would be lost.
pub(crate) fn badge_from(
    iced: fn(&Theme, Status) -> iced_aw::style::badge::Style,
    b: &BoxSource,
    label: Option<Color>,
) -> impl Fn(&Theme, Status) -> iced_aw::style::badge::Style + Clone + use<> {
    use iced_aw::style::badge::Style;

    let b = *b;

    move |theme, status| {
        let status = match status {
            Status::Hovered => Status::Active,
            status => status,
        };
        let iced = iced(theme, status);
        let background = b.background.map_or(iced.background, Background::Color);
        Style {
            background,
            border_radius: b.radius.or(iced.border_radius),
            border_width: b.width.unwrap_or(iced.border_width),
            border_color: b
                .line
                .map(|line| line.over(painted(Some(background))))
                .or(iced.border_color),
            text_color: label.unwrap_or(iced.text_color),
        }
    }
}

/// [`crate::styles::aw::labeled_frame`] of what it reads: the line, which
/// the frame draws as quads of its own, so that a translucent one lies on
/// what stands under it, and the corners.
pub(crate) fn labeled_frame_from(
    line: Option<Line>,
    radius: Option<Radius>,
) -> impl Fn(&Theme) -> iced_aw::widget::labeled_frame::Style + Clone + use<> {
    use iced_aw::widget::labeled_frame::{Catalog, Style};

    move |theme| {
        let iced = theme.style(&<Theme as Catalog>::default());
        Style {
            color: line.map_or(iced.color, |line| {
                Background::Color(if line.drawn {
                    line.color
                } else {
                    Color::TRANSPARENT
                })
            }),
            radius: radius.unwrap_or(iced.radius),
        }
    }
}

/// What the date picker's style reads from the theme: its panel, the days'
/// colour, that of other months' days, and the chosen and the hovered day's
/// fill and colour. A hovered value `None` is one the theme states nothing
/// for (spec §2, `from_state`), any other one it leaves unstated, `iced_aw`'s
/// own then (spec §10, rule 0).
#[derive(Clone, Copy, Debug)]
pub(crate) struct DatePickerSource {
    pub panel: BoxSource,
    /// The fill of a day at rest, where the theme states one.
    pub day: Option<Color>,
    pub label: Option<Color>,
    pub attenuated: Option<Color>,
    pub selected: (Option<Color>, Option<Color>),
    pub hovered: (Option<Color>, Option<Color>),
}

impl DatePickerSource {
    /// Its days' fills and colours at the opacity drawn at now.
    fn inked(self) -> Self {
        let at = |color: Option<Color>| color.map(ink);
        let pair = |(fill, label)| (at(fill), at(label));
        Self {
            panel: self.panel,
            day: at(self.day),
            label: at(self.label),
            attenuated: at(self.attenuated),
            selected: pair(self.selected),
            hovered: pair(self.hovered),
        }
    }
}

/// [`crate::styles::aw::date_picker`] of what it reads. While the calendar
/// fades in ([`crate::widgets::date_picker`]) what the source states is at
/// the opacity drawn at, as is the theme `iced_aw`'s own style reads.
pub(crate) fn date_picker_from(
    d: &DatePickerSource,
) -> impl Fn(&Theme, Status) -> iced_aw::style::date_picker::Style + Clone + use<> {
    use iced_aw::style::date_picker::{Style, primary};

    let d = *d;

    move |theme, status| {
        let d = d.inked();
        let iced = primary(theme, status);
        let rest = primary(theme, Status::Active);
        let (background, border_color, border_width, border_radius) = d.panel.or((
            iced.background,
            iced.border_color,
            iced.border_width,
            iced.border_radius,
        ));
        let background = match d.panel.background {
            Some(_) => background.scale_alpha(current()),
            None => background,
        };
        let border_color = match d.panel.line {
            Some(_) => ink(border_color),
            None => border_color,
        };
        // The panel shows under a day at rest: `iced_aw` fills each day over
        // it (src/widget/overlay/date_picker.rs, fn day_table).
        let day = match (d.day, d.panel.background) {
            (Some(fill), _) => Background::Color(fill),
            (None, Some(_)) => Background::Color(Color::TRANSPARENT),
            (None, None) => rest.day_background,
        };
        let label = d.label.unwrap_or(rest.text_color);
        let (day_background, text_color) = match status {
            Status::Selected => (
                d.selected.0.map_or(iced.day_background, Background::Color),
                d.selected.1.unwrap_or(iced.text_color),
            ),
            Status::Hovered => (
                in_state(
                    d.hovered.0.map(Background::Color),
                    day,
                    (rest.day_background, iced.day_background),
                ),
                in_state(d.hovered.1, label, (rest.text_color, iced.text_color)),
            ),
            _ => (day, label),
        };
        let (border_color, border_width) = match status {
            // `iced_aw`'s own grey, which it reads from no theme.
            Status::Focused => (ink(iced.border_color), iced.border_width),
            _ => (border_color, border_width),
        };
        Style {
            background,
            border_radius,
            border_width,
            border_color,
            text_color,
            text_attenuated_color: d.attenuated.unwrap_or(iced.text_attenuated_color),
            day_background,
        }
    }
}

/// [`crate::styles::aw::color_picker`] of what it reads: the panel.
pub(crate) fn color_picker_from(
    panel: &BoxSource,
) -> impl Fn(&Theme, Status) -> iced_aw::style::color_picker::Style + Clone + use<> {
    use iced_aw::style::color_picker::{Style, primary};

    let panel = *panel;

    move |theme, status| {
        let iced = primary(theme, status);
        let (background, border_color, border_width, border_radius) = panel.or((
            iced.background,
            iced.border_color,
            iced.border_width,
            iced.border_radius,
        ));
        let (border_color, border_width) = match status {
            Status::Focused => (iced.border_color, iced.border_width),
            _ => (border_color, border_width),
        };
        Style {
            background,
            border_radius,
            border_width,
            border_color,
            ..iced
        }
    }
}

/// [`crate::styles::aw::time_picker`] of what it reads: the panel and the
/// text on it.
pub(crate) fn time_picker_from(
    panel: &BoxSource,
    label: Option<Color>,
) -> impl Fn(&Theme, Status) -> iced_aw::style::time_picker::Style + Clone + use<> {
    use iced_aw::style::time_picker::{Style, primary};

    let panel = *panel;

    move |theme, status| {
        let iced = primary(theme, status);
        let (background, border_color, border_width, border_radius) = panel.or((
            iced.background,
            iced.border_color,
            iced.border_width,
            iced.border_radius,
        ));
        let (border_color, border_width) = match status {
            Status::Focused => (iced.border_color, iced.border_width),
            _ => (border_color, border_width),
        };
        Style {
            background,
            border_radius,
            border_width,
            border_color,
            text_color: label.unwrap_or(iced.text_color),
            // The number chosen keeps `iced_aw`'s own colour on its own
            // fill under it.
            clock_number_color: match status {
                Status::Selected => iced.clock_number_color,
                _ => label.unwrap_or(iced.clock_number_color),
            },
            clock_number_background: iced.clock_number_background,
            clock_dots_color: iced.clock_dots_color,
            clock_hand_color: iced.clock_hand_color,
            clock_hand_width: iced.clock_hand_width,
        }
    }
}

/// [`crate::styles::aw::spinner`] of what it reads: the arc's colour.
pub(crate) fn spinner_from(arc: Color) -> impl Fn(&Theme) -> container::Style + Clone + use<> {
    use iced_widget::container::Style;

    move |_theme| {
        let iced = Style::default();
        Style {
            text_color: Some(arc),
            background: iced.background,
            border: iced.border,
            shadow: iced.shadow,
            snap: iced.snap,
        }
    }
}
