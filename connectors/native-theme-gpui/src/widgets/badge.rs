//! `Badge` (0.8.3 spec, the gpui part, G17): a small label of a status
//! kind, by itself or at the corner of what it counts, drawn from
//! `badge.container` and `badge.label`.

use gpui::{
    AnyElement, App, Hsla, InteractiveElement as _, IntoElement, ParentElement, Pixels, RenderOnce,
    SharedString, StyleRefinement, Styled, Window, div, prelude::FluentBuilder as _, px,
};
use gpui_base::LogicalStyledExt as _;
use gpui_component::{ActiveTheme as _, StyledExt as _};
use native_theme::{PartStyle, ResolvedTheme, StatusKind};

use super::frame::padding_inside;
use super::{ButtonIcon, LabelFont, PartFrame, ThemeSource};
use crate::{Mapped, Unmapped};

/// The padding a badge's theme leaves unstated, on every side:
/// gpui-component's `Badge`'s, `p_0p5` (`badge.rs`, `RenderOnce for Badge`),
/// at the window's rem.
const PADDING: gpui::Rems = gpui::rems(0.125);

/// The highest count shown as it is, unless the application names another:
/// gpui-component's `Badge`'s (`badge.rs`, `Badge::new`).
const MAX: usize = 99;

/// How far a count stands out over the corner of what it counts, above it
/// and, for each of its characters, beyond its end: gpui-component's
/// `Badge`'s at its default size (`badge.rs`, `RenderOnce for Badge`).
const COUNT_OUT: f32 = 3.0;

/// The text size of gpui-component's `Tag` at its default size, `text_xs`
/// (`tag.rs`, `RenderOnce for Tag`), an icon's in it.
const TAG_TEXT: gpui::Rems = gpui::rems(0.75);

/// What a badge paints, from `BadgeWidget` at its kind.
struct Look {
    container: PartStyle,
    colour: Hsla,
    font: LabelFont,
    /// `badge.icon_text_gap`; `None`, no gap, as gpui-component's `Tag`
    /// lays its icon and text (`tag.rs`, `RenderOnce for Tag`).
    gap: Option<Pixels>,
}

impl Look {
    fn of(r: &ResolvedTheme, kind: StatusKind) -> Mapped<Self> {
        let container = r.badge.container(kind);
        if container.stated.is_empty() {
            return Err(Unmapped("badge.container"));
        }
        PartFrame::new(&container, "badge.container")?;
        let label = r.badge.label(kind);
        if label.stated.is_empty() {
            return Err(Unmapped("badge.label"));
        }
        // A caption states its size, weight and line; its family is the
        // body's.
        let label = r.typography.over_body(Some(&label));
        Ok(Self {
            container,
            colour: crate::text_color(&label, "badge.label.color")?,
            font: LabelFont::of(&label, r.typography.line_height_multiplier, "badge.label")?,
            gap: r.badge.icon_text_gap.map(px),
        })
    }
}

/// A badge of a status kind: `badge.container` of the kind in a
/// [`PartFrame`], with a [`count`](Self::count), a [`label`](Self::label) or
/// an [`icon`](Self::icon) in `badge.label`, as high as the part states
/// (adwaita: 13 at least, gnome-rows.md GN-60) and no narrower than that,
/// the icon `badge.icon_text_gap` before the text (kde-breeze: 4, K123),
/// none where the theme leaves it unstated, as gpui-component's `Tag`.
/// With children it stands at their top end corner, where gpui-component's
/// `Badge` has it; without, in a line by itself.
///
/// It is one line high. Kirigami gives a badge of several lines other
/// corners (kde-more.md K123), which the theme model does not state, so a
/// text in it never wraps.
///
/// Without a native theme, and where the theme leaves the badge unstated,
/// it is gpui-component's `Badge` in the theme's colour of the kind at the
/// corner of its children, and its status `Tag` for a label or without
/// children, where a `Badge` would take no room.
pub struct Badge {
    kind: StatusKind,
    count: Option<usize>,
    max: usize,
    label: Option<SharedString>,
    icon: Option<ButtonIcon>,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl Badge {
    /// A badge of `kind` with nothing in it, which shows nothing.
    #[must_use]
    pub fn new(kind: StatusKind) -> Self {
        Self {
            kind,
            count: None,
            max: MAX,
            label: None,
            icon: None,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// A count; none is shown at 0.
    #[must_use]
    pub fn count(mut self, count: usize) -> Self {
        self.count = Some(count);
        self
    }

    /// The highest count shown as it is, 99 by default; a higher one is
    /// shown as this one and a plus sign.
    #[must_use]
    pub fn max(mut self, max: usize) -> Self {
        self.max = max;
        self
    }

    /// A text, in place of the count.
    #[must_use]
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// An icon before the text, as high as it, or alone.
    #[must_use]
    pub fn icon(mut self, icon: impl Into<ButtonIcon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// The text it shows: its label, else its count above 0.
    fn text(&self) -> Option<SharedString> {
        self.label.clone().or_else(|| {
            let count = self.count.filter(|count| *count > 0)?;
            Some(if count > self.max {
                format!("{}+", self.max).into()
            } else {
                count.to_string().into()
            })
        })
    }

    fn fallback(self, window: &Window, cx: &App) -> AnyElement {
        use gpui_component::badge::Badge as Upstream;
        use gpui_component::tag::Tag;
        let text = self.text();
        if self.children.is_empty() && text.is_none() && self.icon.is_none() {
            return div()
                .flex_none()
                .refine_style(&self.style)
                .into_any_element();
        }
        if self.children.is_empty() || self.label.is_some() {
            let tag = match self.kind {
                StatusKind::Error => Tag::danger(),
                StatusKind::Warning => Tag::warning(),
                StatusKind::Success => Tag::success(),
                _ => Tag::info(),
            };
            let tag = tag
                .children(
                    self.icon
                        .map(|icon| icon.drawn(TAG_TEXT.to_pixels(window.rem_size()))),
                )
                .children(text);
            if self.children.is_empty() {
                return tag.flex_none().refine_style(&self.style).into_any_element();
            }
            return div()
                .relative()
                .refine_style(&self.style)
                .children(self.children)
                .child(div().absolute().top_0().inset_e(px(0.), cx).child(tag))
                .into_any_element();
        }
        let theme = cx.theme();
        let colour = match self.kind {
            StatusKind::Error => theme.danger,
            StatusKind::Warning => theme.warning,
            StatusKind::Success => theme.success,
            _ => theme.info,
        };
        let badge = Upstream::new()
            .max(self.max)
            .count(self.count.unwrap_or_default())
            .color(colour)
            .children(self.children);
        let badge = match self.icon.map(ButtonIcon::upstream) {
            Some(Ok(icon)) if text.is_none() => badge.icon(icon),
            _ => badge,
        };
        div()
            .flex_none()
            .child(badge)
            .refine_style(&self.style)
            .into_any_element()
    }
}

impl Styled for Badge {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for Badge {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Badge {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let look = ThemeSource::of(cx).and_then(|t| t.look(|r| Look::of(r, self.kind)));
        let Some(look) = look else {
            return self.fallback(window, cx);
        };
        let Ok(frame) = PartFrame::new(&look.container, "badge.container") else {
            return self.fallback(window, cx);
        };
        let text = self.text();
        // How far a count reaches out over the corner.
        let out = match (&self.label, &text) {
            (None, Some(count)) => Some(COUNT_OUT * count.chars().count() as f32),
            _ => None,
        };
        let shown = text.is_some() || self.icon.is_some();
        let [top, right, bottom, left] = padding_inside(
            &look.container,
            [f32::from(PADDING.to_pixels(window.rem_size())); 4],
            "badge.container",
        );
        let size = look.font.size;
        let line = look
            .font
            .line_height
            .to_pixels(size.into(), window.rem_size());
        let [least_width, least_height] = look.container.min_size;
        let [_, most_height] = look.container.max_size;
        let high = (top + bottom + f32::from(line))
            .max(least_height.unwrap_or_default())
            .min(most_height.unwrap_or(f32::INFINITY));
        let badge = shown.then(|| {
            frame
                .flex_none()
                .flex_row_dir(cx)
                .items_center()
                .justify_center()
                .when_some(look.gap, |badge, gap| badge.gap(gap))
                .min_w(px(high.max(least_width.unwrap_or_default())))
                .when_some(least_height, |badge, least| badge.min_h(px(least)))
                .when_some(most_height, |badge, most| badge.max_h(px(most)))
                .pt(px(top))
                .pr(px(right))
                .pb(px(bottom))
                .pl(px(left))
                .text_color(look.colour)
                .children(self.icon.map(|icon| icon.drawn(size)))
                .children(text.map(|text| {
                    look.font
                        .text()
                        .debug_selector(|| "native-badge-text".into())
                        .whitespace_nowrap()
                        .child(text)
                }))
        });
        if self.children.is_empty() {
            return div()
                .flex()
                .flex_none()
                .debug_selector(|| "native-badge".into())
                .children(badge)
                .refine_style(&self.style)
                .into_any_element();
        }
        div()
            .relative()
            .refine_style(&self.style)
            .children(self.children)
            .children(badge.map(|badge| {
                div()
                    .absolute()
                    .debug_selector(|| "native-badge".into())
                    .flex()
                    .top(px(if out.is_some() { -COUNT_OUT } else { 0.0 }))
                    .inset_e(px(-out.unwrap_or_default()), cx)
                    .child(badge)
            }))
            .into_any_element()
    }
}
