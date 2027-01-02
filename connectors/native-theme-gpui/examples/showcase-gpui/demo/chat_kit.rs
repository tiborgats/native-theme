//! The Data page's samples of what a conversation is grouped by: messages and
//! bubbles of one sender, a bubble's reactions, and attachments in a row that
//! scrolls.

use std::rc::Rc;

use gpui::{App, Div, Entity, Rems, SharedString, Stateful, Window, div, prelude::*, rems};
use gpui_base::LogicalStyledExt as _;
use gpui_component::{
    ActiveTheme, IconName,
    attachment::{AttachmentActions, AttachmentGroup, AttachmentStatus},
    bubble::{Bubble, BubbleGroup, BubbleReactionSide, BubbleReactions, BubbleVariant},
    message::{
        Message, MessageAlignment, MessageContent, MessageFooter, MessageGroup, MessageHeader,
    },
};

use super::{ButtonKind, DemoAttachment, action_button_of, attachment_with, avatar};
use crate::info::{self, InfoExt, InfoRegistry};
use crate::support::SampleIcon;

/// The ids and debug selectors of the samples.
pub(crate) const MESSAGE_GROUP: &str = "data-message-group";
pub(crate) const BUBBLE_GROUP: &str = "data-bubble-group";
pub(crate) const ATTACHMENT_GROUP: &str = "data-attachment-group";

/// The debug selectors of the parts the self-tests look for.
pub(crate) const MESSAGE_HEADER: &str = "data-message-group-header";
pub(crate) const MESSAGE_FOOTER: &str = "data-message-group-footer";
pub(crate) const BUBBLE_REACTIONS: &str = "data-bubble-group-reactions";

/// Who sends the grouped messages and when, and what they read.
const SENDER: &str = "Dana";
const SENT: &str = "10:42";
const DELIVERED: &str = "Delivered";
const MESSAGES: [&str; 2] = [
    "I moved the palette into the preset.",
    "Could you read it once?",
];

/// What the grouped bubbles read, and the reactions to the last.
const BUBBLES: [&str; 2] = ["The tests pass.", "Shall I merge it?"];
const REACTIONS: [&str; 2] = ["+1", "Yes"];

/// The room [`bubble_group`] keeps below its last bubble, as far as
/// upstream's reactions stand out of it (bubble.rs, `RenderOnce for
/// BubbleReactions`), and the space between two reactions, the showcase's
/// own.
const REACTIONS_ROOM: Rems = rems(1.25);
const REACTIONS_GAP: Rems = rems(0.25);

/// The files of [`attachment_group`], as `(card, button, file, size, icon)`,
/// the first two their ids.
pub(crate) const FILES: [(&str, &str, &str, &str, IconName); 3] = [
    (
        "data-attachment-group-notes",
        "data-attachment-group-notes-pin",
        "notes.md",
        "12 KB",
        IconName::Inbox,
    ),
    (
        "data-attachment-group-palette",
        "data-attachment-group-palette-pin",
        "palette.toml",
        "4 KB",
        IconName::Copy,
    ),
    (
        "data-attachment-group-log",
        "data-attachment-group-log-pin",
        "build.log",
        "96 KB",
        IconName::Settings,
    ),
];

/// What the samples of this module keep: which of [`FILES`] are pinned.
#[derive(Default)]
pub(crate) struct ChatKit {
    pinned: [bool; FILES.len()],
}

impl ChatKit {
    /// Pin the file at `ix`, or unpin it.
    pub(crate) fn toggle_pin(&mut self, ix: usize) {
        if let Some(pinned) = self.pinned.get_mut(ix) {
            *pinned = !*pinned;
        }
    }

    /// Which of [`FILES`] are pinned, for a self-test.
    #[cfg(test)]
    pub(crate) fn pinned(&self) -> [bool; FILES.len()] {
        self.pinned
    }
}

/// A `MessageGroup` of two messages of one sender: the first under a
/// `MessageHeader` with the name and the time, the last over a
/// `MessageFooter` with its delivery, and beside it the sender's Avatar,
/// which reports itself.
pub(crate) fn message_group(ui: &Entity<InfoRegistry>, cx: &App) -> Stateful<Div> {
    let last = MESSAGES.len().saturating_sub(1);
    MessageGroup::new()
        .children(MESSAGES.into_iter().enumerate().map(|(ix, text)| {
            Message::new()
                .alignment(MessageAlignment::Start)
                .when(ix == 0, |message| {
                    message.header(
                        MessageHeader::new().child(
                            div()
                                .debug_selector(|| MESSAGE_HEADER.into())
                                .child(format!("{SENDER}, {SENT}")),
                        ),
                    )
                })
                // A Message without an avatar has no room for one, so each
                // has it, and the texts stand in one column.
                .avatar(avatar(ui, format!("{MESSAGE_GROUP}-avatar-{ix}"), SENDER))
                .content(
                    MessageContent::new()
                        .bubble(Bubble::new().with_variant(BubbleVariant::Muted).child(text)),
                )
                .when(ix == last, |message| {
                    message.footer(
                        MessageFooter::new().child(
                            div()
                                .debug_selector(|| MESSAGE_FOOTER.into())
                                .child(DELIVERED),
                        ),
                    )
                })
        }))
        .info(ui, MESSAGE_GROUP, info::chat_kit::message_group(cx.theme()))
        .debug_selector(|| MESSAGE_GROUP.into())
}

/// A `BubbleGroup` of two bubbles of one sender, the last with
/// `BubbleReactions` on its lower edge. The reactions stand out of the
/// bubble by a fixed 1.25 rem (bubble.rs, `RenderOnce for
/// BubbleReactions`), so the group keeps that room below itself; that and
/// the space between the reactions are the showcase's own.
pub(crate) fn bubble_group(ui: &Entity<InfoRegistry>, cx: &App) -> Stateful<Div> {
    let last = BUBBLES.len().saturating_sub(1);
    BubbleGroup::new()
        .pb(REACTIONS_ROOM)
        .children(BUBBLES.into_iter().enumerate().map(|(ix, text)| {
            Bubble::new()
                .alignment(MessageAlignment::Start)
                .with_variant(BubbleVariant::Muted)
                .child(text)
                .when(ix == last, |bubble| {
                    bubble.reactions(
                        BubbleReactions::new()
                            .side(BubbleReactionSide::Bottom)
                            .alignment(MessageAlignment::End)
                            .child(
                                div()
                                    .flex_row_dir(cx)
                                    .gap(REACTIONS_GAP)
                                    .debug_selector(|| BUBBLE_REACTIONS.into())
                                    .children(REACTIONS),
                            ),
                    )
                })
        }))
        .info(ui, BUBBLE_GROUP, info::chat_kit::bubble_group(cx.theme()))
        .debug_selector(|| BUBBLE_GROUP.into())
}

/// An `AttachmentGroup` of [`FILES`], `icons` their media, each card with an
/// `AttachmentActions` of one button that hands `on_pin` the card's index;
/// `kit` holds which are pinned. The cards are wider than the group, so it
/// scrolls sideways, and its ends fade into the page's background.
pub(crate) fn attachment_group(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    kit: &ChatKit,
    icons: [SampleIcon; FILES.len()],
    on_pin: impl Fn(&usize, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let on_pin = Rc::new(on_pin);
    let cards = FILES
        .into_iter()
        .zip(icons)
        .zip(kit.pinned)
        .enumerate()
        .map(|(ix, (((id, button, file, size, _), icon), pinned))| {
            let on_pin = on_pin.clone();
            let pin = action_button_of(
                ui,
                cx,
                ButtonKind::Bordered,
                button,
                if pinned { "Unpin" } else { "Pin" },
                "pins the file or unpins it, which its description says",
                move |_, window, cx| on_pin(&ix, window, cx),
            );
            let description = if pinned {
                SharedString::from(format!("{size}, pinned"))
            } else {
                size.into()
            };
            attachment_with(
                ui,
                cx,
                DemoAttachment {
                    id,
                    status: AttachmentStatus::Complete,
                    icon,
                    file,
                    description,
                },
                Some(AttachmentActions::new().child(pin)),
                None::<fn(&gpui::ClickEvent, &mut Window, &mut App)>,
            )
            .flex_none()
        });
    AttachmentGroup::new(SharedString::from(format!("{ATTACHMENT_GROUP}-row")))
        .with_edge_fade(cx.theme().background)
        .children(cards)
        .info(
            ui,
            ATTACHMENT_GROUP,
            info::chat_kit::attachment_group(cx.theme(), FILES.len()),
        )
        .debug_selector(|| ATTACHMENT_GROUP.into())
}
