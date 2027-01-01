//! The time a focus ring stays without a key (`FocusIndicator::timeout_ms`)
//! on each widget that draws its own ring; the check box's and the radio
//! button's are in `checkbox/tests/ring_tests.rs`.

use std::sync::Arc;

use iced_core::keyboard::{self, key};
use iced_core::time::{Duration, Instant};
use iced_core::widget::operation::focusable;
use iced_core::window::RedrawRequest;
use iced_core::{Color, Length, Size, mouse};
use native_theme::{
    ButtonRule, ComboBoxRule, FocusIndicator, FocusKind, ListRule, PartPatch, Preset,
    ResolvedTheme, SegmentedControlRule, SliderRule, Stroke, SwitchRule, TabRule, ThemeContext,
    ThemePatch, WidgetState,
};

use super::drop_down::tests::{framed, key_event, near};
use super::text_field::tests::TestResult;
use super::{
    Button, ButtonKind, Column, DropDown, El, List, ListRow, Segmented, Slider, TabBar, Table,
    Window,
};
use crate::Mapped;

const SIZE: Size = Size::new(400.0, 200.0);
const RED: Color = Color::from_rgb(1.0, 0.0, 0.0);
const STAY: Duration = Duration::from_millis(3000);

/// kde-breeze, each widget's own focus a red ring that goes [`STAY`] after
/// the last key.
fn ringed() -> ResolvedTheme {
    let mut ring = FocusIndicator::new(
        FocusKind::Ring,
        Stroke::uniform(2.0, native_theme::Color::rgb(1.0, 0.0, 0.0)),
        Stroke::None,
        1.0,
        None,
        None,
    );
    ring.timeout_ms = Some(3000);
    let part = || PartPatch::new().focus(Some(Arc::new(ring.clone())));
    let at = WidgetState::FOCUSED;
    let patch = ThemePatch::new()
        .switch(SwitchRule::new().states(at).track(part()))
        .button(ButtonRule::new().states(at).body(part()))
        .combo_box(ComboBoxRule::new().states(at).field(part()))
        .segmented_control(SegmentedControlRule::new().states(at).segment(part()))
        .slider(SliderRule::new().states(at).thumb(part()))
        .tab(TabRule::new().states(at).tab(part()))
        .list(ListRule::new().states(at).container(part()));
    native_theme::Theme::preset(Preset::KdeBreeze)
        .with_patch(patch)
        .resolve(&ThemeContext::light())
}

fn label(text: &str) -> El<'_> {
    iced_widget::text(text).size(14.0).into()
}

/// The widgets of `r`, each with its name.
fn widgets(r: &ResolvedTheme) -> Mapped<[(&'static str, El<'static>); 8]> {
    let labels = || vec![label("One"), label("Two")];
    let options: &[&str] = &["One", "Two"];
    let slider = Slider::new(r, 0.0..=10.0_f32, 5.0, |_| ())?;
    let list = List::new(r, labels().into_iter().map(ListRow::new), None, |_| ())?;
    let columns = vec![Column::new(label("Name")), Column::new(label("Size"))];
    let table = Table::new(r, columns, vec![labels(), labels()], None, |_| ())?;
    Ok([
        ("switch", framed(crate::switch(r, false, Some(()))?, None)),
        (
            "button",
            framed(
                Button::new(r, ButtonKind::Plain, label("One"))?.on_press_maybe(Some(())),
                None,
            ),
        ),
        (
            "drop-down",
            framed(DropDown::new(r, options, None, |_| ())?, None),
        ),
        (
            "segmented control",
            framed(Segmented::new(r, labels(), 0, |_| ())?, None),
        ),
        ("slider", framed(slider, None)),
        (
            "tab bar",
            framed(
                TabBar::new(r, labels(), 0, |_| ())?.width(Length::Fixed(300.0)),
                None,
            ),
        ),
        ("list", framed(list, None)),
        ("table", framed(table, None)),
    ])
}

/// Whether the window drawn now holds a red pixel.
fn shows_red(window: &mut Window<'_>) -> bool {
    let shot = window.shot(1.0);
    let (width, height) = (SIZE.width as u32, SIZE.height as u32);
    (0..height)
        .flat_map(|y| (0..width).map(move |x| (x, y)))
        .any(|(x, y)| near(window.pixel(&shot, 1.0, x, y), RED, 1.0))
}

/// The ring a Tab brings stays 3000 ms, the frame that takes it away asked
/// for at that moment; the focus stays, and the next key shows the ring
/// again. A widget that did not hand its ring to `Focus::see` would keep it
/// for good.
#[test]
fn each_widgets_ring_goes_without_a_key_and_comes_back() -> TestResult {
    let away = mouse::Cursor::Unavailable;
    let tab = || key_event(keyboard::Key::Named(key::Named::Tab), None, false);
    for (name, element) in widgets(&ringed())? {
        let mut window = Window::new(element, SIZE)?;
        let _ = window.redraw_at(Instant::now());
        assert!(!shows_red(&mut window), "{name}: unfocused");

        let before = Instant::now();
        let _ = window.event(tab(), away);
        let after = Instant::now();
        window.operate_chained(focusable::focus_next());
        // The frames that end the focus's own fades, then the last before
        // the ring goes.
        for ms in [0, 1000, 2000] {
            let _ = window.redraw_at(after + Duration::from_millis(ms));
        }
        let asked = window
            .redraw_at(before + STAY - Duration::from_millis(1))
            .asked;
        let RedrawRequest::At(at) = asked else {
            return Err(format!("{name}: asked for {asked:?}").into());
        };
        assert!(before + STAY <= at && at <= after + STAY, "{name}");
        assert!(shows_red(&mut window), "{name}: before its time");

        let _ = window.redraw_at(at);
        assert!(!shows_red(&mut window), "{name}: at its time");
        assert!(window.holds_focus(), "{name}: the focus stays");

        assert!(window.event(tab(), away).redraw, "{name}: the next key");
        // A tab's ring fades in again, as its tab's focus does.
        let again = Instant::now();
        for ms in [0, 1000] {
            let _ = window.redraw_at(again + Duration::from_millis(ms));
        }
        assert!(shows_red(&mut window), "{name}: after the next key");
    }
    Ok(())
}
