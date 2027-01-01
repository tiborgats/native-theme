//! Where a message's text stands between its icon and its close button
//! (`message.label_align`).

use native_theme::{StatusKind, TitleAlign};

use super::scene_read::{PaintedGlyphs, scene_glyphs};
use super::*;
use crate::widgets::Message;

/// The left and right ends of the one line painted in `name`'s box, from
/// that box's left edge, and the box's width: of its four glyphs, one
/// advance apart, the first's left and an advance past the last's.
fn line(cx: &mut VisualTestContext, name: &'static str) -> [f32; 3] {
    let room = bounds(cx, name);
    let mut lefts: Vec<f32> = cx.update(|window, _| {
        let scale = window.scale_factor();
        let area = room.scale(scale);
        scene_glyphs(window)
            .into_iter()
            .filter(|(glyph, _)| area.contains(&glyph.center()))
            .map(|(glyph, _)| f32::from(glyph.left()) / scale - f32::from(room.left()))
            .collect()
    });
    lefts.sort_by(f32::total_cmp);
    assert_eq!(lefts.len(), 4, "{name}: {lefts:?}");
    let advance = (lefts[3] - lefts[0]) / 3.0;
    [lefts[0], lefts[3] + advance, f32::from(room.size.width)]
}

/// A message's title and its text stand at the start of the room between
/// the icon and the close button where the theme states no place, as before,
/// in its middle where it says so, and at its end; and at the other side in
/// a right-to-left window. Without the reader they stand at the start.
#[gpui::test]
fn a_messages_text_stands_where_the_theme_says(base: &mut TestAppContext) {
    for (place, rtl, want) in [
        (None, false, 0.0),
        (Some(TitleAlign::Start), false, 0.0),
        (Some(TitleAlign::Center), false, 0.5),
        (Some(TitleAlign::End), false, 1.0),
        (None, true, 1.0),
        (Some(TitleAlign::Center), true, 0.5),
        (Some(TitleAlign::End), true, 0.0),
    ] {
        let mut r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
        r.message.label_align = place;
        let mut app = TestAppContext::build_with_text_system(
            base.dispatcher.clone(),
            None,
            std::sync::Arc::new(PaintedGlyphs),
        );
        let cx = window_with_preset_resolved(
            &mut app,
            &r,
            Box::new(|_, _| {
                div()
                    .w(px(400.))
                    .child(
                        Message::new("m", StatusKind::Information, "text")
                            .title("name")
                            .on_close(|_, _, _| {}),
                    )
                    .into_any_element()
            }),
        );
        if rtl {
            cx.update(|_, cx| gpui_base::LayoutDirection::Rtl.set_global(cx));
        }
        cx.update(|window, _| window.refresh());
        redraw(cx);
        for name in ["native-message-title", "native-message-text"] {
            let [left, right, room] = line(cx, name);
            assert!(room > 200.0, "{name}: the room, {room}");
            let before = (room - (right - left)) * want;
            assert!(
                (left - before).abs() <= 1.0,
                "{place:?}, right to left {rtl}, {name}: {left} of {before}"
            );
        }
    }
}
