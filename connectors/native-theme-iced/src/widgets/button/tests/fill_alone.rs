//! A body whose fades name its fill alone, as WinUI's buttons' do.

use native_theme::{Edges, FadeDrawn, FlagFade, Paint, PartStated, Stroke, Timing, Transition};

use super::*;
use crate::widgets::text_field::tests::Swatch;

const LENGTH: f32 = 10.0;

/// kde-breeze whose push and tool buttons are black, line, label and all,
/// and white under the pointer, their fill fading both ways over 80 ms.
fn fading() -> ResolvedTheme {
    let (black, white) = (native_theme::Color::BLACK, native_theme::Color::WHITE);
    let transition = Transition {
        duration_ms: 80,
        delay_ms: 0,
        timing: Timing::Linear,
    };
    let fill = FlagFade::new(
        WidgetState::HOVER,
        WidgetState::NONE,
        PartStated::FILL,
        FadeDrawn::Both,
        transition,
    );
    let mut patch = ThemePatch::new();
    for (state, color) in [(WidgetState::NONE, black), (WidgetState::HOVER, white)] {
        let part = PartPatch::new()
            .fill(Paint::solid(color))
            .stroke(Stroke::uniform(1.0, color))
            .padding(Edges::all(8.0))
            .fades(Some([fill].into()));
        let label = TextPatch::new().color(color);
        patch = patch
            .button(
                ButtonRule::new()
                    .states(state)
                    .body(part.clone())
                    .label(label.clone()),
            )
            .toolbar(
                ToolbarRule::new()
                    .states(state)
                    .button(part)
                    .button_label(label),
            );
    }
    let mut r = kde();
    r.apply_patch(&patch);
    r
}

/// Halfway through the fade the fill is halfway and the line and the label
/// are their new state's already, as the pointer comes and as it goes. Did
/// the line or the label follow the fill, it would be halfway too.
#[test]
fn the_fill_fades_alone() -> TestResult {
    let r = fading();
    let none = mouse::Cursor::Unavailable;
    let (black, white) = ([0; 3], [255; 3]);
    for kind in [ButtonKind::Plain, ButtonKind::Toolbar] {
        let button = Button::new(&r, kind, Element::new(Swatch(LENGTH)))?.on_press_maybe(Some(()));
        let mut b = Followed::new(button)?;
        let content = (Layout::new(&b.timed.window.node).children().next())
            .and_then(|button| button.children().next())
            .ok_or("no label")?
            .bounds();
        let label = (content.center_x() as u32, content.center_y() as u32);
        let over = b.over;
        for (ms, cursor, pen, fill) in [
            (0, none, black, 0.0),
            (100, over, white, 0.0),
            (140, over, white, 0.5),
            (180, over, white, 1.0),
            (300, none, black, 1.0),
            (340, none, black, 0.5),
            (380, none, black, 0.0),
        ] {
            let frame = b.timed.at(ms, cursor);
            let what = format!("{kind:?}, {ms}");
            assert_eq!(frame.px(b.line), pen, "{what}: the line");
            assert_eq!(frame.px(label), pen, "{what}: the label");
            assert_between(frame.px(b.fill), black, white, fill, &what);
        }
    }
    Ok(())
}
