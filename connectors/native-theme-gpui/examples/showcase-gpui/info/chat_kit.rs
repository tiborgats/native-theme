//! What the Data page's samples of `demo::chat_kit` report about themselves.

use gpui_component::theme::Theme;

use super::{WidgetInfo, claim};

/// The fill and the text of the Muted bubbles the samples hold.
fn muted_bubble(info: WidgetInfo, t: &Theme) -> WidgetInfo {
    info.color(claim(
        "bubble bg",
        "muted",
        t.muted,
        "gpui-component/bubble.rs:231",
    ))
    .color(claim(
        "bubble text",
        "foreground",
        t.foreground,
        "gpui-component/bubble.rs:232",
    ))
    .config(
        "bubble border-radius",
        format!("radius_2xl(): {}px", t.radius_2xl().as_f32()),
    )
}

/// The `MessageGroup` of two messages of one sender
/// (`demo::chat_kit::message_group`).
pub fn message_group(t: &Theme) -> WidgetInfo {
    muted_bubble(WidgetInfo::new("MessageGroup"), t)
        .color(claim(
            "MessageHeader text",
            "muted_foreground",
            t.muted_foreground,
            "gpui-component/message.rs:376",
        ))
        .color(claim(
            "MessageFooter text",
            "muted_foreground",
            t.muted_foreground,
            "gpui-component/message.rs:518",
        ))
        .not_themeable("header and footer font", "text_xs at a medium weight, on lines 1.25 times as high: rems, so the platform's font size, and settable, each applying the caller's refinement last; native-theme states no message (gpui-component/message.rs, RenderOnce for MessageHeader and MessageFooter)")
        .not_themeable("gap", "gap_2 between the messages, settable the same way (gpui-component/message.rs, RenderOnce for MessageGroup)")
        .instance("messages", "two of one sender: the first under a MessageHeader, the last over a MessageFooter, which stands under the bubble's column and not under the avatar")
}

/// The `BubbleGroup` of two bubbles of one sender
/// (`demo::chat_kit::bubble_group`).
pub fn bubble_group(t: &Theme) -> WidgetInfo {
    muted_bubble(WidgetInfo::new("BubbleGroup"), t)
        .color(claim(
            "BubbleReactions bg",
            "muted",
            t.muted,
            "gpui-component/bubble.rs:405",
        ))
        .color(claim(
            "BubbleReactions text",
            "foreground",
            t.foreground,
            "gpui-component/bubble.rs:406",
        ))
        .color(claim(
            "BubbleReactions border, 3px",
            "background",
            t.background,
            "gpui-component/bubble.rs:404",
        ))
        .config(
            "BubbleReactions border-radius",
            format!("radius_full(): {}px", t.radius_full().as_f32()),
        )
        .not_themeable("reactions' place", "1.25rem below the bubble and 0.75rem in from its side, literals in rems (gpui-component/bubble.rs, RenderOnce for BubbleReactions); BubbleReactions takes a side and an alignment")
        .not_themeable("gap", "gap_2 between the bubbles, settable: a BubbleGroup applies the caller's refinement last (gpui-component/bubble.rs, RenderOnce for BubbleGroup)")
        .instance("bubbles", "two of one sender, the last with two reactions, plain texts; BubbleReactions::action takes a Button in their place")
        .instance("room below", "1.25rem, the showcase's own (demo::chat_kit::REACTIONS_ROOM): as far as the reactions stand out of the last bubble, so they stay in the group")
        .instance("gap between the reactions", "0.25rem, the showcase's own (demo::chat_kit::REACTIONS_GAP)")
}

/// The `AttachmentGroup` of `cards` cards
/// (`demo::chat_kit::attachment_group`).
pub fn attachment_group(t: &Theme, cards: usize) -> WidgetInfo {
    WidgetInfo::new("AttachmentGroup")
        .color(claim(
            "fade at an end that hides cards",
            "background",
            t.background,
            "showcase",
        ))
        .not_themeable("fade", "1.5rem wide, in the colour AttachmentGroup::with_edge_fade is given, here the window's (gpui-component/attachment.rs, RenderOnce for AttachmentGroup)")
        .not_themeable("gap", "gap_3 between the cards, settable: the group applies the caller's refinement last (gpui-component/attachment.rs, RenderOnce for AttachmentGroup)")
        .instance("cards", format!("{cards}, in a row wider than the group, which scrolls sideways; each Attachment and the button in its AttachmentActions reports itself"))
}
