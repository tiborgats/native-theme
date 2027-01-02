//! A date field's popup in a window lower than it is: its content scrolls.
//! A popup that fits is laid without any of this.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    AnyElement, App, Div, ElementId, FocusHandle, Hsla, InteractiveElement as _, IntoElement,
    ParentElement as _, Pixels, Point, ScrollHandle, Styled as _, Window, div, px, rems,
};
use gpui_component::{ActiveTheme as _, ElementExt as _, window_paddings};

use crate::widgets::frame::padding_inside;
use crate::widgets::menu::VIEWPORT_MARGIN;
use crate::widgets::scroll_bar::{again, reveal_focused};
use crate::widgets::{PartFrame, ThemeSource, scroll_area};

/// The padding of gpui-component's popover round its date picker's calendar
/// (`time/date_picker.rs`, `p_3`).
const KIT_PADDING: gpui::Rems = gpui::rems(0.75);

/// The home of the popup's panel.
const HOME: &str = "calendar.popup";

/// What the content was laid out in last.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Laid {
    /// Its height.
    height: Pixels,
    /// The height of the area a popup shown beyond its window lies in.
    beyond: Option<Pixels>,
}

/// What of a popup's scrolling lasts between frames.
#[derive(Clone)]
pub(super) struct Low {
    handle: ScrollHandle,
    laid: Rc<Cell<Laid>>,
    /// What had the focus as the scrolled content was last drawn.
    focused: Rc<Cell<Option<FocusHandle>>>,
    /// One round each part over the rows of dates, which tells whether it
    /// holds the focus.
    parts: [FocusHandle; 3],
}

impl Low {
    pub(super) fn new(cx: &App) -> Self {
        Self {
            handle: ScrollHandle::new(),
            laid: Rc::default(),
            focused: Rc::default(),
            parts: std::array::from_fn(|_| cx.focus_handle()),
        }
    }

    /// Shows the content from its top, as the popup opens.
    pub(super) fn from_top(&self) {
        self.handle.set_offset(Point::default());
        self.focused.set(None);
    }

    /// How the popup is laid in this frame.
    pub(super) fn now(&self, window: &Window, cx: &App) -> LowNow {
        let laid = self.laid.get();
        let most = most(laid, window, cx);
        let scrolls = laid.height > most;
        // A press shows what it is made on where it is.
        let moved = scrolls && {
            let now = window.focused(cx);
            self.focused.replace(now.clone()) != now && window.last_input_was_keyboard()
        };
        LowNow {
            reveal: moved.then(|| self.handle.clone()),
            kept: self.clone(),
            most,
            scrolls,
        }
    }
}

/// [`Low`] in one frame.
pub(super) struct LowNow {
    /// Set where a key has just moved the focus in a content that scrolls:
    /// what has it is to be scrolled into view.
    pub(super) reveal: Option<ScrollHandle>,
    kept: Low,
    /// The most the content is high.
    most: Pixels,
    scrolls: bool,
}

impl LowNow {
    /// The content's parts over the rows of dates, top to bottom, each
    /// brought into view as the focus comes to it.
    pub(super) fn parts(&self, parts: [AnyElement; 3]) -> [AnyElement; 3] {
        if !self.scrolls {
            return parts;
        }
        let mut focuses = self.kept.parts.iter();
        parts.map(|part| {
            let Some(focus) = focuses.next() else {
                return part;
            };
            let part = div().flex().flex_col().track_focus(focus).child(part);
            match self.reveal.clone() {
                Some(handle) => {
                    let focus = focus.clone();
                    part.on_prepaint(move |bounds, window, cx| {
                        reveal_focused(&handle, &focus, bounds, window, cx);
                    })
                }
                None => part,
            }
            .into_any_element()
        })
    }

    /// `content`, scrolling in an area of its own, named `id`, where it is
    /// higher than the window leaves the popup.
    pub(super) fn laid(self, id: impl Into<ElementId>, content: Div, cx: &App) -> Div {
        let (laid, scrolls) = (self.kept.laid, self.scrolls);
        let content = content.on_prepaint(move |bounds, window, cx| {
            let now = Laid {
                height: bounds.size.height,
                beyond: beyond(window),
            };
            if laid.replace(now) != now && (scrolls || now.height > most(now, window, cx)) {
                again(window, cx);
            }
        });
        if !scrolls {
            return content;
        }
        div().flex().flex_col().child(
            scroll_area(id, &self.kept.handle, content)
                .on_panel(panel(cx).1)
                .h(self.most)
                .flex_none(),
        )
    }
}

/// The popup's padding over and under its content, in px, where the theme
/// states its panel, and the fill it lies on.
fn panel(cx: &App) -> (Option<f32>, Option<Hsla>) {
    let themed = ThemeSource::of(cx).and_then(|t| {
        t.look(|r| {
            let part = &r.calendar.popup;
            if part.stated.is_empty() {
                return Err(crate::Unmapped(HOME));
            }
            PartFrame::new(part, HOME)?;
            let [top, _, bottom, _] = padding_inside(part, [0.0; 4], HOME);
            Ok((Some(top + bottom), crate::fill_color(part)))
        })
    });
    themed.unwrap_or((None, Some(cx.theme().popover)))
}

/// The most the content of a popup `laid` so is high: the room of the window
/// inside the shadow it draws itself, or of the area beyond it, less the
/// margin gpui-base keeps at each edge and the panel's padding.
fn most(laid: Laid, window: &Window, cx: &App) -> Pixels {
    let room = laid.beyond.unwrap_or_else(|| {
        crate::widgets::overlay::within(window.viewport_size(), &window_paddings(window)).height
    });
    let padding = match panel(cx).0 {
        Some(padding) => px(padding),
        None => rems(KIT_PADDING.0 + KIT_PADDING.0).to_pixels(window.rem_size()),
    };
    (room - px(VIEWPORT_MARGIN + VIEWPORT_MARGIN) - padding).max(px(0.0))
}

/// The height of the area a popup may be placed in beyond the window, while
/// it is laid out there.
#[cfg(feature = "gpui-fast")]
fn beyond(window: &Window) -> Option<Pixels> {
    window.beyond_window_area().map(|area| area.size.height)
}

#[cfg(not(feature = "gpui-fast"))]
fn beyond(_: &Window) -> Option<Pixels> {
    None
}
