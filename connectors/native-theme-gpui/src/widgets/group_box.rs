//! [`group_box_mnemonic`]: content under a title read with mnemonics, in the
//! theme's group box, `group_box.*`.

use std::panic::Location;
use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, Element, ElementId, FocusHandle, GlobalElementId, InspectorElementId,
    InteractiveElement as _, IntoElement, LayoutId, ParentElement as _, Pixels, Refineable as _,
    RenderOnce, SharedString, Styled as _, TextAlign, Window, div,
};
use gpui_component::ActiveTheme as _;
use gpui_component::group_box::GroupBox;
use native_theme::fonts::{MnemonicControl, MnemonicControlKind, MnemonicEffect};
use native_theme::{ResolvedTheme, WidgetState};

use super::dim::Dim;
use super::mnemonic::{self, Act, GROUP_BOX, LabelOwner};
use crate::Mapped;
use crate::geometry::GroupBoxStyles;
use crate::mapping::builders;

/// `content` in the theme's group box as it looks in `state`
/// (`WidgetState::NONE`, or `DISABLED` where its controls are), under
/// `title`, which is read as Qt reads a group box's title with mnemonics:
/// `&Appearance` shows `Appearance`, its A underlined as the theme's mode
/// says ([`Button::mnemonics`](super::Button::mnemonics) has the same rules).
///
/// The box is gpui-component's `GroupBox` in the styles
/// [`geometry::group_box`](crate::geometry::group_box) gives one, what the
/// theme leaves unstated being gpui-component's. A disabled one's frame and
/// title are each dimmed by `colors.disabled_opacity` where the theme states
/// no other look for it than at rest.
///
/// Where the theme states a mnemonic mode (`typography.mnemonic_underline`,
/// kde-breeze), Alt and the letter give the focus to the first Tab stop in
/// the box, which is not clicked nor changed; where there is none, nothing
/// changes and the key is used up
/// (`native_theme::fonts::MnemonicEffect::FocusFirstChild`, kde-more.md K619,
/// K657). A disabled [`Button`](super::Button), [`Checkbox`](super::Checkbox),
/// [`Radio`](super::Radio) or [`TextField`](super::TextField) before another
/// of these stops it, nothing taking the focus; another disabled widget is
/// passed over, and so is any before a widget that is none of these. A
/// disabled box takes no letter. A group box that can be checked is not
/// built.
///
/// Its element id is the place in the code it is called at and its title: of
/// two boxes of one title made at the same place, as in a loop, each goes in
/// an element with an id of its own.
///
/// ```rust,no_run
/// use native_theme_gpui::native_theme::{ResolvedTheme, WidgetState};
/// use native_theme_gpui::widgets::{Checkbox, group_box_mnemonic};
///
/// # fn f(resolved: &ResolvedTheme) -> native_theme_gpui::Mapped<gpui_kit::AnyElement> {
/// let wrap = Checkbox::new("wrap").label("Wrap lines");
/// group_box_mnemonic(resolved, WidgetState::NONE, "&Appearance", wrap)
/// # }
/// ```
///
/// # Errors
///
/// As [`geometry::group_box`](crate::geometry::group_box).
#[track_caller]
pub fn group_box_mnemonic(
    r: &ResolvedTheme,
    state: WidgetState,
    title: &str,
    content: impl IntoElement,
) -> Mapped<AnyElement> {
    let title = SharedString::from(title.to_owned());
    let place = ElementId::from(Location::caller());
    let named = ElementId::from((place, title.clone()));
    let titled = Titled {
        id: ElementId::from((named, GROUP_BOX)),
        state,
        styles: styles(r, state)?,
        dim: Dim::of(r),
        title,
        content: content.into_any_element(),
    };
    Ok(titled.into_any_element())
}

/// The styles of a group box in `state`.
pub(super) fn styles(r: &ResolvedTheme, state: WidgetState) -> Mapped<GroupBoxStyles> {
    let (g, dim) = (&r.group_box, Dim::of(r));
    let homes = if state.contains(WidgetState::DISABLED) {
        [
            "group_box.container(DISABLED).fill",
            "group_box.container(DISABLED).stroke.color",
            "group_box.title(DISABLED)",
        ]
    } else {
        [
            "group_box.container(NONE).fill",
            "group_box.container(NONE).stroke.color",
            "group_box.title(NONE)",
        ]
    };
    builders::group_box_of(
        r,
        &dim.part(state, |state| g.container(state)),
        &dim.text(state, |state| g.title(state)),
        homes,
    )
}

/// A group box whose title is read with mnemonics.
pub(super) struct Titled {
    id: ElementId,
    state: WidgetState,
    styles: GroupBoxStyles,
    dim: Dim,
    /// The title as written.
    title: SharedString,
    content: AnyElement,
}

impl RenderOnce for Titled {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            state,
            styles,
            dim,
            title,
            content,
        } = self;
        let focus = window
            .use_keyed_state((id.clone(), "focus"), cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        let mark = mnemonic::mark_of(&title);
        if mark.is_some() {
            let enabled = !state.contains(WidgetState::DISABLED);
            let control = MnemonicControl::new(mark, enabled, true, MnemonicControlKind::GroupBox);
            let path = window.with_global_id(id.clone(), |path, _| path.clone());
            let holder = focus.clone();
            let act: Act = Rc::new(move |effect, window, cx| {
                if effect == MnemonicEffect::FocusFirstChild {
                    focus_first_child(&holder, &path, window, cx);
                }
            });
            let key = (id.clone(), "mnemonic");
            mnemonic::offer(key, control, Some(&focus), act, window, cx);
        }
        let mut title_style = styles.title;
        if title_style.text.color.is_none() && state.contains(WidgetState::DISABLED) {
            // gpui-component's own colour of a title (group_box.rs,
            // `RenderOnce for GroupBox`), which the theme states none for.
            let own = cx.theme().muted_foreground;
            title_style.text.color = Some(dim.own_label(state, own));
        }
        let owner = LabelOwner::Title {
            centred: title_style.text.text_align == Some(TextAlign::Center),
        };
        let label = mnemonic::lined(
            &title,
            super::paragraph::laid(mnemonic::shown(&title, true), None, false, None, None),
            mnemonic::line_mode(cx),
            owner,
        );
        let mut group = GroupBox::new()
            .title(
                div()
                    .debug_selector(|| "native-group-box-title".into())
                    .child(label),
            )
            .title_style(title_style)
            .content_style(styles.content)
            .child(content);
        group.style().refine(&styles.root);
        Holding {
            id,
            focus,
            child: group.into_any_element(),
        }
    }
}

/// Gives the focus to the first child of the group box that `holder` holds
/// and that stands at `path`, in the Tab order; nothing where it has none or
/// a disabled one of the connector's stands before it (K619, K657).
fn focus_first_child(
    holder: &FocusHandle,
    path: &GlobalElementId,
    window: &mut Window,
    cx: &mut App,
) {
    let before = window.focused(cx);
    // The box itself is no Tab stop, so the steps from it start at the
    // window's first, whichever child had the focus.
    holder.focus(window, cx);
    let child = super::overlay::step_within(holder, window, cx);
    if child.is_some_and(|child| !mnemonic::stopped_before(&child, path, window, cx)) {
        return;
    }
    match before {
        Some(before) => before.focus(window, cx),
        None => window.blur(cx),
    }
}

/// An element that holds its child's focus (`FocusHandle::contains`) and
/// takes none itself, where a `div` that tracks a focus takes it at a press
/// on a place nothing else takes. Its id begins the path of every element in
/// the box: gpui puts the type name of a component without state, as
/// gpui-component's `GroupBox` is, before what that holds.
struct Holding {
    id: ElementId,
    focus: FocusHandle,
    child: AnyElement,
}

impl Element for Holding {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn source_location(&self) -> Option<&'static Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (self.child.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        window.set_focus_handle(&self.focus, cx);
        self.child.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(window, cx);
    }
}
