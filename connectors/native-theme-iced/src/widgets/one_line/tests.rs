use iced_core::Padding;
use native_theme::WidgetState;

use super::*;
use crate::widgets::baseline::tests::{FIRA, Metrics, baseline_row, theme};
use crate::widgets::text_field::tests::{El, TestResult, Window};
use crate::widgets::window_scale;

/// A title's baseline falls on the row Qt rounds it to in its line's box
/// (K188).
#[test]
fn a_title_stands_on_qt_s_row() -> TestResult {
    for size in [12.0_f32, 14.0, 18.0] {
        let r = theme(size);
        let face = Metrics::of(size);
        let title = OneLine {
            font: Some(FIRA),
            ..OneLine::new(&r, &r.combo_box.label(WidgetState::NONE), "H")
        };
        let padded: El<'_> = iced_widget::container(Element::from(title))
            .padding(Padding::new(10.0))
            .into();
        let element = window_scale(Some(1.0), padded);
        let mut window = Window::new(element, Size::new(60.0, 60.0))?;
        let shot = window.shot(1.0);
        let around = Rectangle::with_size(window.size);
        let row = 10.0 + face.line / 2.0 + face.centre + 0.5;
        assert_eq!(
            baseline_row(&window, &shot, 1.0, around),
            Some(row.floor() as u32),
            "{size} px"
        );
    }
    Ok(())
}
