//! [`group_box`]: content under a title in the theme's group box,
//! `group_box.*`.

#[cfg(feature = "iced_aw")]
use iced_core::Background;
use iced_core::layout::{self, Layout};
use iced_core::widget::{Operation, Tree};
use iced_core::{
    Clipboard, Element, Event, Length, Padding, Point, Rectangle, Shell, Size, Theme, Vector,
    Widget, mouse, overlay, renderer, svg, text,
};
use native_theme::fonts::{MnemonicControl, MnemonicControlKind};
use native_theme::{
    Direction, GroupBoxWidget, ResolvedTheme, TitleAlign, TitlePlacement, WidgetState,
};
#[cfg(feature = "iced_aw")]
use native_theme::{PartStated, TextStated};

use super::MnemonicLine;
use super::checkbox::{Checkbox, Checked};
use super::mnemonic::Owner;
use super::row::{label_color, part_opacity};
use super::text_line::TextLine;
use crate::mapping::{line_width, padding_inside};
use crate::paint::{Look, look_box};
#[cfg(feature = "iced_aw")]
use crate::toolkit::styles::faded_as_one;
use crate::{Mapped, Unmapped};

/// `content` in the theme's group box as it looks in `state`
/// (`WidgetState::NONE`, or `DISABLED` where its controls are):
/// `group_box.container(state)`'s box, the `title` on one line inside it at
/// its top, in `group_box.title(state)`'s font, size, line and colour (the
/// letters `typography.body`'s where the theme states none for it), the box
/// and the title of a `DISABLED` one each at `colors.disabled_opacity`
/// where the theme states no other look for it than at rest, at the
/// side `group_box.title_align` names, `group_box.title_padding` in from the
/// line, shortened with "…" where it is wider than its room; the content
/// `title_padding.bottom` under the title, in the container's padding at its
/// other sides. Without a title the container's padding goes round all four
/// sides. From right to left the title stands mirrored.
///
/// Where `group_box.title_placement` is `Above` the title stands on top of
/// the box, `title_padding`'s left or right in from the box's side, and the
/// box begins `title_padding.bottom` under it (over it where that is
/// negative), the content in the container's padding on all four sides.
///
/// Where the theme states no side the title stands where reading starts;
/// where it states no padding for it, it is the first line inside the
/// container's padding, the content directly under it.
///
/// A theme that states nothing of a group box gives, with the `iced_aw`
/// feature, `iced_aw`'s `LabeledFrame`, whose line the title stands in;
/// without it, the title over the content and no box.
///
/// The title's font is the theme's with the `system-fonts` feature, the
/// renderer's own without it.
///
/// ```rust,no_run
/// use native_theme_iced::native_theme::{ResolvedTheme, WidgetState};
/// use native_theme_iced::widgets::group_box;
///
/// # fn f(resolved: &ResolvedTheme) -> native_theme_iced::Mapped<iced::Element<'static, ()>> {
/// group_box(resolved, WidgetState::NONE, Some("Appearance"), iced::widget::text("…"))
/// # }
/// ```
///
/// # Errors
///
/// [`crate::Unmapped`] where the theme states a box the painter cannot draw
/// ([`super::part_box`]) or a side of the title this version does not know.
pub fn group_box<'a, Message, Renderer>(
    r: &ResolvedTheme,
    state: WidgetState,
    title: Option<&'a str>,
    content: impl Into<Element<'a, Message, Theme, Renderer>>,
) -> Mapped<Element<'a, Message, Theme, Renderer>>
where
    Message: 'a,
    Renderer: text::Renderer<Font = iced_core::Font> + 'a,
{
    let style = r.typography.over_body(Some(&r.group_box.title(state)));
    let color = label_color(r, state, |state| r.group_box.title(state));
    let label = title.map(|title| TextLine::new(r, &style, title).color_maybe(color).into());
    titled(r, state, label, content.into())
}

/// [`group_box`] whose title is read as Qt reads a group box's title with
/// mnemonics ([`super::MnemonicLine`]): `&Appearance` shows `Appearance`,
/// its A underlined as the theme's mode says. Under a
/// [`super::window_scale`] Alt and the letter give the focus to the first
/// widget inside it that takes the focus, in the order iced lays them out,
/// and nothing else changes; where none does, nothing changes and the key
/// is used up (`native_theme::fonts::MnemonicEffect::FocusFirstChild`,
/// K619, K657). A disabled child in front stops it, nothing taking the
/// focus, where the child is this crate's push button, check box, radio
/// button or text field; another disabled widget is passed over, or
/// focused, as iced's operations meet it. A disabled box (`state`
/// `DISABLED`) takes no letter. One that can be checked is
/// [`group_box_checkable`].
///
/// # Errors
///
/// As [`group_box`].
pub fn group_box_mnemonic<'a, Message, Renderer>(
    r: &ResolvedTheme,
    state: WidgetState,
    title: &str,
    content: impl Into<Element<'a, Message, Theme, Renderer>>,
) -> Mapped<Element<'a, Message, Theme, Renderer>>
where
    Message: 'a,
    Renderer: text::Renderer<Font = iced_core::Font> + 'a,
{
    let line = mnemonic_title(r, state, title);
    let enabled = !state.contains(WidgetState::DISABLED);
    let control = MnemonicControl::new(line.key(), enabled, true, MnemonicControlKind::GroupBox);
    let inner = titled(r, state, Some(line.into()), content.into())?;
    Ok(Element::new(Owner {
        control,
        buddy: None,
        inner,
    }))
}

/// A group box that can be checked, as Qt's `QGroupBox` is where it is
/// checkable: [`group_box`] whose title is a check box of the theme
/// ([`Checkbox`]) in `group_box.title`'s letters, `checked` or not, which
/// asks `on_toggle` for the other state. `content` is given whether its
/// controls are enabled, and builds them so: while the box is checked, and
/// not while it is unchecked or has no message (K1177); the box and its
/// title stay enabled while it is unchecked, and are disabled without a
/// message.
///
/// The check box takes the focus, before what is inside the box in the Tab
/// order (K1177), and toggles by a click and by Space as [`Checkbox`] has
/// it. The title is read as Qt reads a label with mnemonics
/// ([`MnemonicLine`], `&&` for a literal `&`): under a
/// [`super::window_scale`] Alt and its letter toggle the box and give it the
/// focus, on its turn too where controls share the letter (K619, K650,
/// K657).
///
/// ```rust,no_run
/// use native_theme_iced::native_theme::ResolvedTheme;
/// use native_theme_iced::widgets::{Checkbox, Checked, group_box_checkable};
///
/// # #[derive(Clone)] enum Message { Backup(bool), Hourly(bool) }
/// # fn f(r: &ResolvedTheme, on: bool) -> native_theme_iced::Mapped<iced::Element<'static, Message>> {
/// let hourly = Checkbox::new(r, iced::widget::text("Hourly"), Checked::Off)?;
/// group_box_checkable(r, "&Back up", on, Some(Message::Backup), |enabled| {
///     hourly.on_toggle_maybe(enabled.then_some(Message::Hourly))
/// })
/// # }
/// ```
///
/// # Errors
///
/// As [`group_box`] and [`Checkbox::new`].
pub fn group_box_checkable<'a, Message, Renderer, Content>(
    r: &ResolvedTheme,
    title: &str,
    checked: bool,
    on_toggle: Option<impl Fn(bool) -> Message + 'a>,
    content: impl FnOnce(bool) -> Content,
) -> Mapped<Element<'a, Message, Theme, Renderer>>
where
    Message: Clone + 'a,
    Renderer: text::Renderer<Font = iced_core::Font> + svg::Renderer + 'a,
    Content: Into<Element<'a, Message, Theme, Renderer>>,
{
    let enabled = on_toggle.is_some();
    let state = if enabled {
        WidgetState::NONE
    } else {
        WidgetState::DISABLED
    };
    let checked_now = if checked { Checked::On } else { Checked::Off };
    let title = Checkbox::mnemonic(r, mnemonic_title(r, state, title), checked_now)?
        .on_toggle_maybe(on_toggle)
        .in_a_title();
    let content = content(enabled && checked).into();
    titled(r, state, Some(title.into()), content)
}

/// `title` read with mnemonics, in `group_box.title(state)`'s letters.
fn mnemonic_title(r: &ResolvedTheme, state: WidgetState, title: &str) -> MnemonicLine {
    let style = r.typography.over_body(Some(&r.group_box.title(state)));
    let line = MnemonicLine::new(r, &style, title);
    match label_color(r, state, |state| r.group_box.title(state)) {
        Some(color) => line.color(color),
        None => line,
    }
}

/// `content` in the theme's group box under `label` ([`group_box`]).
fn titled<'a, Message, Renderer>(
    r: &ResolvedTheme,
    state: WidgetState,
    label: Option<Element<'a, Message, Theme, Renderer>>,
    content: Element<'a, Message, Theme, Renderer>,
) -> Mapped<Element<'a, Message, Theme, Renderer>>
where
    Message: 'a,
    Renderer: text::Renderer<Font = iced_core::Font> + 'a,
{
    let g = &r.group_box;
    let part = g.container(state);
    #[cfg(feature = "iced_aw")]
    if is_unstated(g) {
        let label = label.unwrap_or_else(|| iced_widget::text("").into());
        let frame = iced_aw::widget::LabeledFrame::new(label, content);
        let dim = part_opacity(r, state, state, |state| g.container(state), "group_box")?;
        let style = crate::styles::aw::labeled_frame(r)?;
        // `iced_aw` draws the frame as lines that lie over each other at its
        // corners, where a translucent one shows twice: the dimmed line is
        // the colour it has on the window's background.
        let window = r.colors.window.background.map(crate::to_color);
        let frame = super::labeled_frame(r, frame)?.style(move |theme| {
            let own = style(theme);
            iced_aw::widget::labeled_frame::Style {
                color: match (own.color, window) {
                    (Background::Color(line), Some(window)) if dim < 1.0 => {
                        Background::Color(faded_as_one(window, window, line, dim))
                    }
                    (line, _) => line.scale_alpha(dim),
                },
                ..own
            }
        });
        return Ok(frame.into());
    }
    let line = line_width(&part);
    let padding = padding_inside(&part, Padding::new(line));
    let above = is_above(g)?;
    let title = match label {
        Some(label) => Some(Title {
            label,
            align: align_of(g, r.context.direction)?,
            padding: match g.title_padding {
                Some(own) => {
                    let (left, right) = match r.context.direction {
                        Direction::Rtl => (own.right, own.left),
                        _ => (own.left, own.right),
                    };
                    // Above the frame its distances count from the frame's
                    // sides, and its own top is the widget's.
                    let (top, line) = if above {
                        (0.0, 0.0)
                    } else {
                        (own.top + line, line)
                    };
                    Padding {
                        top,
                        right: right + line,
                        bottom: own.bottom,
                        left: left + line,
                    }
                }
                None if above => Padding::ZERO,
                None => Padding {
                    bottom: 0.0,
                    ..padding
                },
            },
        }),
        None => None,
    };
    let (title, over) = if above { (None, title) } else { (title, None) };
    let laid = Element::new(Titled {
        title,
        content,
        padding,
    });
    let home = if state.contains(WidgetState::DISABLED) {
        "group_box.container(DISABLED)"
    } else {
        "group_box.container(NONE)"
    };
    let dim = part_opacity(r, state, state, |state| g.container(state), home)?;
    let framed = look_box(Look::of(&part, home, None)?.at_opacity(dim), laid);
    Ok(match over {
        None => framed,
        title => Element::new(Titled {
            title,
            content: framed,
            padding: Padding::ZERO,
        }),
    })
}

/// Whether the title stands on top of the frame
/// (`group_box.title_placement`): inside where the theme states none.
fn is_above(g: &GroupBoxWidget) -> Mapped<bool> {
    match g.title_placement {
        None | Some(TitlePlacement::Inside) => Ok(false),
        Some(TitlePlacement::Above) => Ok(true),
        Some(_) => Err(Unmapped("group_box.title_placement")),
    }
}

/// Whether the theme states nothing of its group box.
#[cfg(feature = "iced_aw")]
fn is_unstated(g: &GroupBoxWidget) -> bool {
    g.container(WidgetState::NONE).stated == PartStated::default()
        && g.title(WidgetState::NONE).stated == TextStated::default()
        && g.title_align.is_none()
        && g.title_padding.is_none()
        && g.title_placement.is_none()
}

/// Where the title stands on the screen: left, middle or right.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Side {
    Left,
    Middle,
    Right,
}

/// The side `group_box.title_align` names, read in `direction`.
fn align_of(g: &GroupBoxWidget, direction: Direction) -> Mapped<Side> {
    let rtl = direction == Direction::Rtl;
    match g.title_align {
        None | Some(TitleAlign::Start) => Ok(if rtl { Side::Right } else { Side::Left }),
        Some(TitleAlign::Center) => Ok(Side::Middle),
        Some(TitleAlign::End) => Ok(if rtl { Side::Left } else { Side::Right }),
        Some(_) => Err(Unmapped("group_box.title_align")),
    }
}

/// A group box's title, where it stands and how far from the box's edges
/// (`bottom`: from the content).
struct Title<'a, Message, Renderer> {
    label: Element<'a, Message, Theme, Renderer>,
    align: Side,
    padding: Padding,
}

/// The content, under the title where there is one, `padding` in from the
/// box's edges.
struct Titled<'a, Message, Renderer> {
    title: Option<Title<'a, Message, Renderer>>,
    content: Element<'a, Message, Theme, Renderer>,
    padding: Padding,
}

impl<'a, Message, Renderer> Titled<'a, Message, Renderer> {
    /// The content, then the title.
    fn elements(&self) -> impl Iterator<Item = &Element<'a, Message, Theme, Renderer>> {
        std::iter::once(&self.content).chain(self.title.iter().map(|title| &title.label))
    }

    fn elements_mut(&mut self) -> impl Iterator<Item = &mut Element<'a, Message, Theme, Renderer>> {
        std::iter::once(&mut self.content)
            .chain(self.title.iter_mut().map(|title| &mut title.label))
    }
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for Titled<'_, Message, Renderer>
where
    Renderer: renderer::Renderer,
{
    fn children(&self) -> Vec<Tree> {
        self.elements().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        let elements: Vec<_> = self.elements().collect();
        tree.diff_children(&elements);
    }

    fn size(&self) -> Size<Length> {
        let own = self.content.as_widget().size();
        Size::new(own.width.fluid(), own.height.fluid())
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let own = Widget::size(self);
        let limits = limits.width(own.width).height(own.height);
        let mut trees = tree.children.iter_mut();
        let (Some(below), above) = (trees.next(), trees.next()) else {
            return layout::Node::new(Size::ZERO);
        };
        let title = self.title.as_mut().zip(above).map(|(title, tree)| {
            let room = limits.loose().shrink(title.padding);
            let node = title.label.as_widget_mut().layout(tree, renderer, &room);
            (node, title.align, title.padding)
        });
        let top = match &title {
            Some((node, _, padding)) => {
                (padding.top + node.size().height + padding.bottom).max(0.0)
            }
            None => self.padding.top,
        };
        let inner = Padding {
            top,
            ..self.padding
        };
        let content = self
            .content
            .as_widget_mut()
            .layout(below, renderer, &limits.shrink(inner))
            .move_to(Point::new(inner.left, inner.top));
        let least = title
            .as_ref()
            .map(|(node, _, padding)| node.size().width + padding.left + padding.right);
        let wanted = Size::new(
            (content.size().width + inner.left + inner.right).max(least.unwrap_or_default()),
            content.size().height + inner.top + inner.bottom,
        );
        let size = limits.resolve(own.width, own.height, wanted);
        let mut nodes = vec![content];
        nodes.extend(title.map(|(node, align, padding)| {
            let free = size.width - padding.left - padding.right - node.size().width;
            let x = padding.left
                + match align {
                    Side::Left => 0.0,
                    Side::Middle => free / 2.0,
                    Side::Right => free,
                };
            node.move_to(Point::new(x, padding.top))
        }));
        layout::Node::with_children(size, nodes)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        operation.container(None, layout.bounds());
        operation.traverse(&mut |operation| {
            let laid: Vec<_> = self
                .elements_mut()
                .zip(&mut tree.children)
                .zip(layout.children())
                .collect();
            // The title first: a check box in it is before the content in
            // the Tab order (K1177).
            for ((element, tree), layout) in laid.into_iter().rev() {
                element
                    .as_widget_mut()
                    .operate(tree, layout, renderer, operation);
            }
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
        for ((element, tree), layout) in self
            .elements_mut()
            .zip(&mut tree.children)
            .zip(layout.children())
        {
            element.as_widget_mut().update(
                tree, event, layout, cursor, renderer, clipboard, shell, viewport,
            );
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        (self.elements().zip(&tree.children).zip(layout.children()))
            .map(|((element, tree), layout)| {
                element
                    .as_widget()
                    .mouse_interaction(tree, layout, cursor, viewport, renderer)
            })
            .max()
            .unwrap_or_default()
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
        for ((element, tree), layout) in self.elements().zip(&tree.children).zip(layout.children())
        {
            element
                .as_widget()
                .draw(tree, renderer, theme, style, layout, cursor, viewport);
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
        self.content.as_widget_mut().overlay(
            tree.children.first_mut()?,
            layout.children().next()?,
            renderer,
            viewport,
            translation,
        )
    }
}

#[cfg(test)]
mod tests;
