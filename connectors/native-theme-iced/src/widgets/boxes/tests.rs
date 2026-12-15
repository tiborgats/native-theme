use iced_core::layout::Layout;
use iced_core::{Length, Size};
use iced_widget::Space;
use native_theme::{Preset, Theme as Model, ThemeContext};

use super::*;
use crate::widgets::text_field::tests::{El, TestResult, Window};

/// kde-breeze's status bar draws its line along the top edge alone (B19):
/// the top row is the line, the rows under it and the side columns the
/// bar's fill.
#[test]
fn a_status_bar_draws_one_line() -> TestResult {
    for context in [ThemeContext::light(), ThemeContext::dark()] {
        let r = Model::preset(Preset::KdeBreeze).resolve(&context);
        let bar: El<'_> = status_bar(
            &r,
            Space::new()
                .width(Length::Fixed(100.0))
                .height(Length::Fixed(30.0)),
        )?;
        let mut window = Window::new(bar, Size::new(120.0, 50.0))?;
        let size = Layout::new(&window.node).bounds().size();
        assert!(size.width >= 100.0 && size.height >= 30.0, "{size:?}");
        let shot = window.shot(1.0);
        let pixel = |x, y| window.pixel(&shot, 1.0, x, y);
        let (line, fill) = (pixel(50, 0), pixel(50, 15));
        assert_ne!(line, fill, "no line at the top");
        for (x, y) in [(50, 1), (50, 29), (0, 15), (99, 15)] {
            assert_eq!(pixel(x, y), fill, "{x}, {y}: a line");
        }
    }
    Ok(())
}

/// Each box maps under every bundled preset in both schemes, and lays its
/// content out inside the part's padding inside its stroke.
#[test]
fn each_box_maps_and_pads_its_content() -> TestResult {
    type BoxFn = fn(&ResolvedTheme, El<'static>) -> Mapped<El<'static>>;
    type PartFn = fn(&ResolvedTheme) -> PartStyle;
    let boxes: [(&str, BoxFn, PartFn); 5] = [
        ("popover", |r, c| popover(r, c), |r| r.popover.panel.clone()),
        (
            "status_bar",
            |r, c| status_bar(r, c),
            |r| r.status_bar.bar.clone(),
        ),
        (
            "tool_bar",
            |r, c| tool_bar(r, c),
            |r| r.toolbar.bar(WidgetState::NONE),
        ),
        (
            "card",
            |r, c| card(r, c),
            |r| r.card.container(WidgetState::NONE),
        ),
        ("dialog", |r, c| dialog(r, c), |r| r.dialog.panel.clone()),
    ];
    for preset in Preset::ALL {
        for context in [ThemeContext::light(), ThemeContext::dark()] {
            let r = Model::preset(*preset).resolve(&context);
            for (name, make, part) in boxes {
                let content: El<'static> = Space::new()
                    .width(Length::Fixed(40.0))
                    .height(Length::Fixed(20.0))
                    .into();
                let built = make(&r, content).map_err(|e| format!("{preset:?} {name}: {e}"))?;
                let window = Window::new(built, Size::new(400.0, 400.0))?;
                let p = padding_inside(&part(&r), Padding::ZERO);
                let size = Layout::new(&window.node).bounds().size();
                let want = Size::new(40.0 + p.left + p.right, 20.0 + p.top + p.bottom);
                assert_eq!(size, want, "{preset:?} {name}");
            }
        }
    }
    Ok(())
}

/// The close button is there where the preset's icon set names a close
/// icon (`IconRole::WindowClose`) and its icon loads, which a bundled set's
/// always does; nothing where the set names none. A bundled set names one,
/// so the test cannot pass on presets that have none.
#[test]
fn close_button_is_a_flat_button_with_the_close_icon() -> TestResult {
    let mut bundled = 0;
    for preset in Preset::ALL {
        let r = Model::preset(*preset).resolve(&ThemeContext::light());
        let set = r.icons.set;
        let named = native_theme::icons::icon_name(IconRole::WindowClose, set);
        let ours: Option<El<'_>> = close_button(&r, ())?;
        let is_bundled = matches!(
            set,
            native_theme::icons::IconSet::Material | native_theme::icons::IconSet::Lucide
        );
        match (named, ours) {
            (None, None) => {}
            (None, Some(_)) => {
                return Err(
                    format!("{preset:?}: a close button, but {set:?} names no icon").into(),
                );
            }
            (Some(name), None) if is_bundled => {
                return Err(format!("{preset:?}: no close button, {set:?} names {name}").into());
            }
            (Some(_), None) => {}
            (Some(_), Some(ours)) => {
                bundled += usize::from(is_bundled);
                let ours = Window::new(ours, Size::new(200.0, 200.0))?;
                let size = Layout::new(&ours.node).bounds().size();
                assert!(
                    size.width > 0.0 && size.height > 0.0,
                    "{preset:?}: {size:?}"
                );
            }
        }
    }
    assert!(
        bundled > 0,
        "no preset of a bundled set states a close icon"
    );
    Ok(())
}
