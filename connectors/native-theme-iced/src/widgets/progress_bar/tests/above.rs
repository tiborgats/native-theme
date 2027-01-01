//! The value's text above the groove (`progress_bar.label_layout`
//! `GtkProgressBar`).

use super::*;

/// The text stands at the bar's top from the side reading starts at, the
/// groove `label_gap` under it, as long as the bar and as high as without a
/// text; the room at the bar's end is not read. A busy bar has no text and
/// no room for it. Without the layout's reader the text stands at the
/// bar's end and shortens the groove.
#[test]
fn the_text_stands_above_the_groove() -> TestResult {
    for direction in [Direction::Ltr, Direction::Rtl] {
        let mut r = native_theme::Theme::preset(Preset::KdeBreeze)
            .resolve(&ThemeContext::light().with_direction(direction));
        r.progress_bar.label_layout = Some(native_theme::ProgressLabelLayout::GtkProgressBar);
        r.progress_bar.label_gap = Some(6.0);
        r.progress_bar.label_end_inset = Some(9.0);
        let (busy, none, _, own) = laid(&r, None, "40%")?;
        assert_eq!((busy.width, busy.height, busy.y), (280.0, own, 0.0));
        assert!(none.is_none(), "a busy bar's text");

        let (groove, text, _, height) = laid(&r, Some(0.4), "40%")?;
        let text = text.ok_or("no text")?;
        assert_eq!((groove.x, groove.width), (0.0, 280.0), "{direction:?}");
        assert_eq!(groove.height, own, "{direction:?}");
        assert_eq!(text.y, 0.0, "{direction:?}");
        assert!((groove.y - text.height - 6.0).abs() < 0.01, "{groove:?}");
        assert!((height - groove.y - own).abs() < 0.01, "{height}");
        let start = if direction == Direction::Rtl {
            280.0 - text.width
        } else {
            0.0
        };
        assert!((text.x - start).abs() < 0.01, "{direction:?}: {text:?}");
    }
    Ok(())
}
