use iced_core::Padding;
use native_theme::WidgetState;

use super::*;
use crate::widgets::baseline::tests::{FIRA, Metrics, baseline_row, theme};
use crate::widgets::text_field::tests::{El, TestResult, Window};
use crate::widgets::window_scale;

/// An "H" in [`FIRA`] as a title of [`theme`]'s `r`.
pub(crate) fn title(r: &ResolvedTheme) -> OneLine<'static, iced_core::Font> {
    OneLine {
        font: Some(FIRA),
        ..OneLine::new(r, &r.combo_box.label(WidgetState::NONE), "H")
    }
}

/// A title's baseline falls on the row Qt rounds it to in its line's box
/// (K188), also where the baseline's place in the line is half a device
/// pixel, which the renderer rounds up: 46.75 in a line of 60 at scale 2.
#[test]
fn a_title_stands_on_qt_s_row() -> TestResult {
    for (size, scale) in [(12.0_f32, 1.0), (14.0, 1.0), (18.0, 1.0), (50.0, 2.0)] {
        let r = theme(size);
        let face = Metrics::of(size);
        let padded: El<'_> = iced_widget::container(Element::from(title(&r)))
            .padding(Padding::new(10.0))
            .into();
        let element = window_scale(Some(scale), padded);
        let mut window = Window::new(element, Size::new(80.0, 80.0))?;
        let shot = window.shot(scale);
        let around = Rectangle::with_size(window.size);
        let row = scale * (10.0 + face.line / 2.0 + face.centre) + 0.5;
        assert_eq!(
            baseline_row(&window, &shot, scale, around),
            Some(row.floor() as u32),
            "{size} px at {scale}"
        );
    }
    Ok(())
}
