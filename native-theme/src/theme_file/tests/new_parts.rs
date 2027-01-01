//! The parts and fields 0.8.4 adds: each patched, written to a theme file and
//! read back, over ios-13, which states none of them.

use super::*;

use crate::geometry::StrokeAlign;
use crate::patch::{CaretPatch, CheckboxRule, RadioRule};
use crate::widgets::ResolvedTheme;

/// `patch` over ios-13, after a check that `file` reads as `patch` and that `patch`, written as a
/// theme file's sections, reads back as it was.
fn read_back(patch: &ThemePatch, file: &str) -> Result<ResolvedTheme, Box<dyn std::error::Error>> {
    assert_eq!(&ThemePatch::from_toml(file)?, patch, "{file}");
    let written = toml::to_string(patch)?;
    assert_eq!(&ThemePatch::from_toml(&written)?, patch, "{written}");
    Ok(Theme::preset(Preset::Ios13)
        .with_patch(patch.clone())
        .resolve_current())
}

/// A test of one optional field: ios-13 states none, `$patch` and `$file` state the same and give
/// `$value`, and `$other`, the sections of a neighbouring field alone, gives none.
macro_rules! a_field_is_read_back {
    ($(#[$doc:meta])* $name:ident: $($field:ident).+ = $value:expr; $patch:expr; $file:expr; $other:expr) => {
        $(#[$doc])*
        #[test]
        fn $name() -> TestResult {
            let base = Theme::preset(Preset::Ios13).resolve_current();
            assert_eq!(base.$($field).+, None);
            assert_eq!(read_back(&$patch, $file)?.$($field).+, Some($value));
            let other = ThemePatch::from_toml($other)?;
            let other = Theme::preset(Preset::Ios13).with_patch(other).resolve_current();
            assert_eq!(other.$($field).+, None);
            Ok(())
        }
    };
}

/// A ring of WinUI's shape round a whole control, with GTK's time-out: test inputs.
fn container_ring() -> FocusIndicator {
    let mut ring = FocusIndicator::new(
        FocusKind::Ring,
        Stroke::uniform(2.0, RED),
        Stroke::uniform(1.0, GREEN),
        1.0,
        Some(Corners::uniform(4.0)),
        None,
    );
    ring.offset_sides = Some(5.0);
    ring.timeout_ms = Some(3000);
    ring
}

const CONTAINER_RING: &str = "states = [\"focus_visible\"]\n\
     container.focus = { kind = \"ring\", stroke = { width = 2.0, color = \"#ff0000\" }, \
     inner_stroke = { width = 1.0, color = \"#00ff00\" }, offset = 1.0, offset_sides = 5.0, \
     corners = 4.0, timeout_ms = 3000 }\n";

/// A ring on a check box's and a radio button's container, its offset at the sides and its
/// time-out: stated by the state rule alone, and only on the container.
#[test]
fn a_container_ring_is_read_back() -> TestResult {
    let part = || PartPatch::new().focus(Some(Arc::new(container_ring())));
    let patch = ThemePatch::new()
        .checkbox(
            CheckboxRule::new()
                .states(WidgetState::FOCUS_VISIBLE)
                .container(part()),
        )
        .radio(
            RadioRule::new()
                .states(WidgetState::FOCUS_VISIBLE)
                .container(part()),
        );
    let theme = read_back(
        &patch,
        &format!(
            "[[widgets.checkbox.rules]]\n{CONTAINER_RING}\n[[widgets.radio.rules]]\n{CONTAINER_RING}"
        ),
    )?;
    let base = Theme::preset(Preset::Ios13).resolve_current();
    for (theme, ring) in [(&base, None), (&theme, Some(container_ring()))] {
        for part in [
            theme.checkbox.container(WidgetState::FOCUS_VISIBLE),
            theme.radio.container(WidgetState::FOCUS_VISIBLE),
        ] {
            assert_eq!(part.focus.as_deref(), ring.as_ref());
        }
    }
    for part in [
        theme.checkbox.container(WidgetState::FOCUSED),
        theme.checkbox.container(WidgetState::NONE),
        theme.radio.container(WidgetState::FOCUSED),
        theme.radio.container(WidgetState::NONE),
    ] {
        assert_eq!(part.focus, None);
    }
    assert_eq!(
        theme.checkbox.indicator(WidgetState::FOCUS_VISIBLE),
        base.checkbox.indicator(WidgetState::FOCUS_VISIBLE)
    );
    Ok(())
}

/// An indicator that states neither its offset at the sides nor a time-out is written without
/// them, and a file without them reads as unstated.
#[test]
fn an_indicator_without_a_time_out_is_written_without_one() -> TestResult {
    let ring = FocusIndicator::new(
        FocusKind::Ring,
        Stroke::uniform(2.0, RED),
        Stroke::None,
        1.0,
        None,
        None,
    );
    assert_eq!((ring.offset_sides, ring.timeout_ms), (None, None));
    let patch = ThemePatch::new()
        .checkbox(CheckboxRule::new().container(PartPatch::new().focus(Some(Arc::new(ring)))));
    let written = toml::to_string(&patch)?;
    assert!(!written.contains("timeout_ms"), "{written}");
    assert!(!written.contains("offset_sides"), "{written}");
    assert_eq!(ThemePatch::from_toml(&written)?, patch);
    Ok(())
}

/// The ring's offset at the sides is a number, its time-out a whole one that is not negative; the
/// stroke's alignment changes nothing of what is read.
#[test]
fn an_indicator_s_new_fields_are_checked() -> TestResult {
    let focus = |rest: &str| {
        format!(
            "[[widgets.radio.rules]]\ncontainer.focus = {{ kind = \"ring\", stroke = {{ width = \
             2.0, color = \"#ff0000\", align = \"center\" }}, inner_stroke = \"none\", offset = \
             1.0{rest} }}"
        )
    };
    assert_eq!(
        invalid(ThemePatch::from_toml(&focus(", offset_sides = inf")))?,
        "widgets.radio.rules[0].container.focus.offset_sides"
    );
    for refused in [", timeout_ms = -1", ", timeout_ms = 2.5", ", timeout = 3"] {
        assert!(ThemePatch::from_toml(&focus(refused)).is_err(), "{refused}");
    }
    let theme = Theme::preset(Preset::Ios13)
        .with_patch(ThemePatch::from_toml(&focus(""))?)
        .resolve_current();
    let ring = theme
        .radio
        .container(WidgetState::NONE)
        .focus
        .ok_or("no ring")?;
    assert_eq!(
        ring.stroke,
        Stroke::Uniform {
            width: 2.0,
            color: RED,
            align: StrokeAlign::Center
        }
    );
    Ok(())
}

/// A patched ring whose offset at the sides is no number is dropped, the base's kept.
#[test]
fn an_indicator_of_no_finite_side_offset_is_dropped() {
    let mut ring = container_ring();
    ring.offset_sides = Some(f32::NAN);
    let patch = ThemePatch::new()
        .radio(RadioRule::new().container(PartPatch::new().focus(Some(Arc::new(ring)))));
    assert!(patch.validate().is_err());
    let theme = Theme::preset(Preset::Ios13)
        .with_patch(patch)
        .resolve_current();
    assert_eq!(theme.radio.container(WidgetState::NONE).focus, None);
}

a_field_is_read_back! {
    /// `caret.fade_ms`; another section's time alone states none.
    the_caret_s_fade_is_read_back:
    caret.fade_ms = 300;
    ThemePatch::new().caret(CaretPatch::new().fade_ms(300));
    "[caret]\nfade_ms = 300\n";
    "[timings]\ntooltip_linger_ms = 300\n"
}

/// The caret's section states the fade alone: the blink's times stay the base's, and a key it does
/// not hold is refused.
#[test]
fn the_caret_s_section_holds_the_fade_alone() -> TestResult {
    let base = Theme::preset(Preset::Ios13).resolve_current();
    let theme = Theme::preset(Preset::Ios13)
        .with_patch(ThemePatch::new().caret(CaretPatch::new().fade_ms(120)))
        .resolve_current();
    assert_eq!(theme.caret.blink_on_ms, base.caret.blink_on_ms);
    assert_eq!(theme.caret.blink_off_ms, base.caret.blink_off_ms);
    assert!(ThemePatch::from_toml("[caret]\nblink_on_ms = 500").is_err());
    Ok(())
}
