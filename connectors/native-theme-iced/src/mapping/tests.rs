//! The crate root's widgets, widget parts and fonts on the 0.8.0 model, on
//! themes built for the case: a stated value the presets do not show, or
//! one they leave unstated.

// Each test needs the feature of the function it calls.
#![cfg_attr(not(feature = "widgets"), allow(dead_code, unused_imports))]

use native_theme::{Color, Preset, ResolvedTheme, Theme, ThemeContext, ThemePatch};

use super::Unmapped;

type TestResult = Result<(), Box<dyn std::error::Error>>;

/// The presets, each scheme, each with `patch` laid over it.
fn every_preset_with(patch: &ThemePatch) -> Vec<(Preset, ResolvedTheme)> {
    Preset::ALL
        .iter()
        .flat_map(|&p| {
            [ThemeContext::light(), ThemeContext::dark()]
                .map(|ctx| (p, Theme::preset(p).with_patch(patch.clone()).resolve(&ctx)))
        })
        .collect()
}

/// The presets, each scheme.
fn every_preset() -> Vec<(Preset, ResolvedTheme)> {
    every_preset_with(&ThemePatch::new())
}

/// A colour beyond sRGB keeps the channels iced can hold and has the others
/// at the nearest end of the range, in the palette too; one within it is
/// iced's as it is.
#[test]
fn a_colour_beyond_srgb_is_held_to_iceds_range() -> TestResult {
    let beyond = Color::new(-0.25, 0.5, 1.125, 1.0);
    let held = iced_core::Color::from_rgba(0.0, 0.5, 1.0, 1.0);
    assert_eq!(super::to_color(beyond), held);
    let within = Color::new(0.0, 0.25, 1.0, 0.5);
    let same = iced_core::Color::from_rgba(0.0, 0.25, 1.0, 0.5);
    assert_eq!(super::to_color(within), same);
    let mut r = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
    r.colors.accent.fill = beyond;
    assert_eq!(super::to_palette(&r)?.primary, held);
    Ok(())
}

/// Each public part read gives what the mapping's own read of the part
/// gives, `None` where that read has no value, on every preset and a
/// button's states.
#[cfg(feature = "widgets")]
#[test]
fn the_public_part_reads_are_the_mappings_own() -> TestResult {
    use native_theme::WidgetState;

    use super::borders::{radius, state_line, stroke_width};

    let states = [
        WidgetState::NONE,
        WidgetState::HOVER,
        WidgetState::PRESSED,
        WidgetState::DISABLED,
        WidgetState::DEFAULT,
    ];
    for (preset, r) in every_preset() {
        for state in states {
            let part = r.button.body(state);
            let text = r.button.label(state);
            let at = format!("{preset:?} {state:?}");
            assert_eq!(
                super::stroke_color_of(&part),
                super::borders::line(&part, "h").ok().map(|l| l.color),
                "{at}"
            );
            assert_eq!(
                super::state_stroke_color_of(&part),
                state_line(&part, "h")
                    .ok()
                    .flatten()
                    .and_then(|_| super::stroke_color_of(&part)),
                "{at}"
            );
            assert_eq!(
                super::stroke_width_of(&part),
                stroke_width(&part, "h").ok(),
                "{at}"
            );
            assert_eq!(super::radius_of(&part), radius(&part, "h").ok(), "{at}");
            assert_eq!(
                super::text_color_of(&text),
                super::text_color(&text, "h").ok(),
                "{at}"
            );
            assert_eq!(
                super::state_text_color_of(&text),
                super::state_text_color(&text, "h").ok().flatten(),
                "{at}"
            );
        }
        let part = r.button.body(WidgetState::NONE);
        let own = iced_core::Padding::new(-1.0);
        let padding = super::padding_with(&part, 0.0, own);
        let sides = [padding.top, padding.right, padding.bottom, padding.left];
        for (side, read) in sides.into_iter().zip(super::padding_of(&part)) {
            assert_eq!(read.unwrap_or(own.top), side, "{preset:?}");
        }
    }
    Ok(())
}

const OUTER: Color = Color::new(0.1, 0.2, 0.9, 1.0);
const INNER: Color = Color::new(0.9, 0.8, 0.1, 1.0);

/// A stated period is the spinner's, each preset's own included
/// (kde-breeze's 2000 ms, kde.md B10), and a period of 0 is no period iced
/// can turn by.
#[cfg(feature = "spinner")]
#[test]
fn the_spinner_turns_once_per_stated_period() -> TestResult {
    for (preset, mut r) in every_preset() {
        assert_eq!(
            super::spinner_look(&r)?.period.is_some(),
            r.spinner.period_ms.is_some(),
            "{preset:?}"
        );
        if preset == Preset::KdeBreeze {
            assert_eq!(
                super::spinner_look(&r)?.period,
                Some(std::time::Duration::from_secs(2))
            );
        }
        r.spinner.period_ms = Some(1_200.0);
        assert_eq!(
            super::spinner_look(&r)?.period,
            Some(std::time::Duration::from_millis(1_200)),
            "{preset:?}"
        );
        r.spinner.period_ms = Some(0.0);
        assert_eq!(
            super::spinner_look(&r).err(),
            Some(Unmapped("spinner.period_ms")),
            "{preset:?}"
        );
    }
    Ok(())
}

/// A stated width class is the font's stretch, each class its variant; a
/// style that states none keeps iced's normal stretch, and the class does
/// not change the family.
#[cfg(feature = "system-fonts")]
#[test]
fn a_stated_width_class_is_the_fonts_stretch() -> TestResult {
    use iced_core::font::Stretch;
    use native_theme::{FontWidth, TextStated};

    let r = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
    let mut body = r.typography.body.clone();
    assert!(!body.stated.contains(TextStated::WIDTH));
    let unstated = super::font(&body)?;
    assert_eq!(unstated.stretch, Stretch::Normal);
    body.stated |= TextStated::WIDTH;
    for (class, stretch) in [
        (1, Stretch::UltraCondensed),
        (2, Stretch::ExtraCondensed),
        (3, Stretch::Condensed),
        (4, Stretch::SemiCondensed),
        (5, Stretch::Normal),
        (6, Stretch::SemiExpanded),
        (7, Stretch::Expanded),
        (8, Stretch::ExtraExpanded),
        (9, Stretch::UltraExpanded),
    ] {
        body.width = FontWidth::new(class);
        let font = super::font(&body)?;
        assert_eq!(font.stretch, stretch, "{class}");
        assert_eq!(
            iced_core::Font {
                stretch: Stretch::Normal,
                ..font
            },
            unstated,
            "{class}"
        );
        assert_eq!(
            super::system_font_family(&body)?,
            super::system_font_family(&r.typography.body)?,
            "{class}"
        );
    }
    Ok(())
}

/// A ring with a stated inner stroke draws a second ring inside the first,
/// concentric with it; stated corners are those of the line the offset
/// places, between the two rings, the outer edge grown by the width, and
/// where none are stated the ring is concentric with the field's.
#[cfg(feature = "widgets")]
#[test]
fn a_stated_inner_stroke_and_corners_are_drawn_on_the_ring() -> TestResult {
    use iced_core::border::Radius;
    use iced_core::{Padding, Point, Rectangle, Size};
    use native_theme::{Corners, FocusIndicator, FocusKind, FocusTrigger, Stroke};

    let field = Rectangle::new(Point::new(10.0, 20.0), Size::new(100.0, 30.0));
    for (preset, mut r) in every_preset() {
        r.focus_ring = FocusIndicator::new(
            FocusKind::Ring,
            Stroke::uniform(2.0, OUTER),
            Stroke::uniform(1.0, INNER),
            1.0,
            Some(Corners::uniform(9.0)),
            Some(FocusTrigger::Always),
        );
        let look = super::ring_look(&r, 4.0)?.ok_or("a ring")?;
        let (ring, _) = look.quad(field).ok_or("the ring's quad")?;
        assert_eq!(ring.bounds, field.expand(Padding::new(3.0)), "{preset:?}");
        assert_eq!(ring.border.color, super::to_color(OUTER), "{preset:?}");
        assert_eq!(ring.border.width, 2.0, "{preset:?}");
        assert_eq!(ring.border.radius, Radius::from(11.0), "{preset:?}");
        let (inner, _) = look.inner_quad(field).ok_or("the inner ring's quad")?;
        assert_eq!(inner.bounds, field.expand(Padding::new(1.0)), "{preset:?}");
        assert_eq!(inner.border.color, super::to_color(INNER), "{preset:?}");
        assert_eq!(inner.border.width, 1.0, "{preset:?}");
        assert_eq!(inner.border.radius, Radius::from(9.0), "{preset:?}");

        r.focus_ring.corners = Some(Corners::continuous(4.0));
        let look = super::ring_look(&r, 4.0)?.ok_or("a ring")?;
        let (ring, _) = look.quad(field).ok_or("the ring's quad")?;
        assert_eq!(ring.border.radius, Radius::from(6.0), "{preset:?}");
        let (inner, _) = look.inner_quad(field).ok_or("the inner ring's quad")?;
        assert_eq!(inner.border.radius, Radius::from(4.0), "{preset:?}");

        r.focus_ring.corners = None;
        let look = super::ring_look(&r, 4.0)?.ok_or("a ring")?;
        let (ring, _) = look.quad(field).ok_or("the ring's quad")?;
        assert_eq!(ring.border.radius, Radius::from(7.0), "{preset:?}");
        let (inner, _) = look.inner_quad(field).ok_or("the inner ring's quad")?;
        assert_eq!(inner.border.radius, Radius::from(5.0), "{preset:?}");

        r.focus_ring.inner_stroke = Stroke::None;
        let look = super::ring_look(&r, 4.0)?.ok_or("a ring")?;
        assert_eq!(look.inner_quad(field), None, "{preset:?}");
    }
    Ok(())
}

/// A ring with no stated corners has its inner edge's corners the field's
/// radius plus the offset, floored at 0, and its outer edge's those grown
/// by the width (spec §2, `FocusIndicator`): round a square field, 3 wide
/// at offset -1, the outer radius is 3, not the 2 the field's radius grown
/// by the offset and the width together gives.
#[cfg(feature = "widgets")]
#[test]
fn a_ring_with_no_stated_corners_floors_its_inner_corners_before_the_width() -> TestResult {
    use iced_core::border::Radius;
    use iced_core::{Padding, Point, Rectangle, Size};
    use native_theme::{FocusIndicator, FocusKind, FocusTrigger, Stroke};

    let field = Rectangle::new(Point::new(10.0, 20.0), Size::new(100.0, 30.0));
    for (preset, mut r) in every_preset() {
        r.focus_ring = FocusIndicator::new(
            FocusKind::Ring,
            Stroke::uniform(3.0, OUTER),
            Stroke::None,
            -1.0,
            None,
            Some(FocusTrigger::Always),
        );
        let look = super::ring_look(&r, 0.0)?.ok_or("a ring")?;
        let (ring, _) = look.quad(field).ok_or("the ring's quad")?;
        assert_eq!(ring.bounds, field.expand(Padding::new(2.0)), "{preset:?}");
        assert_eq!(ring.border.width, 3.0, "{preset:?}");
        assert_eq!(ring.border.radius, Radius::from(3.0), "{preset:?}");
    }
    Ok(())
}

/// A focus indicator iced's ring cannot draw is [`Unmapped`]: a fill or an
/// underline, a stroke per side painted with gradients alone, concentric
/// corners; continuous corners are drawn circular (spec §10, rule 2). A
/// stroke per side is drawn all round, as [`Stroke::prevailing`] reduces
/// it, or else in its widest painted side's width and colour.
#[cfg(feature = "widgets")]
#[test]
fn a_focus_indicator_iced_cannot_draw_is_unmapped() -> TestResult {
    use native_theme::{
        CornerRadius, Corners, FocusIndicator, FocusKind, GradientStop, Paint, PaintLayer, Stroke,
        StrokeAlign, StrokeSide,
    };

    let ring = || {
        FocusIndicator::new(
            FocusKind::Ring,
            Stroke::uniform(2.0, OUTER),
            Stroke::None,
            1.0,
            None,
            None,
        )
    };
    let side = || StrokeSide {
        width: 1.0,
        paint: Paint::Solid(INNER),
    };
    for (preset, mut r) in every_preset() {
        r.focus_ring = ring();
        assert!(super::ring_look(&r, 4.0)?.is_some(), "{preset:?}");
        for kind in [FocusKind::Fill, FocusKind::Underline] {
            r.focus_ring = ring();
            r.focus_ring.kind = kind;
            assert_eq!(
                super::ring_look(&r, 4.0).err(),
                Some(Unmapped("focus_ring.kind")),
                "{preset:?} {kind:?}"
            );
        }
        r.focus_ring = ring();
        r.focus_ring.inner_stroke =
            Stroke::sides(side(), side(), side(), side(), StrokeAlign::Inside);
        assert_eq!(
            super::ring_look(&r, 4.0)?.and_then(|look| look.inner),
            Some((super::to_color(INNER), 1.0)),
            "{preset:?}: four equal sides"
        );
        let wide = StrokeSide {
            width: 3.0,
            paint: Paint::Solid(OUTER),
        };
        r.focus_ring.inner_stroke =
            Stroke::sides(side(), side(), wide, side(), StrokeAlign::Inside);
        assert_eq!(
            super::ring_look(&r, 4.0)?.and_then(|look| look.inner),
            Some((super::to_color(OUTER), 3.0)),
            "{preset:?}: the widest side"
        );
        let gradient = || StrokeSide {
            width: 1.0,
            paint: Paint::layers([PaintLayer::LinearGradient {
                angle_deg: 0.0,
                stops: std::sync::Arc::from([
                    GradientStop {
                        offset: 0.0,
                        color: OUTER,
                    },
                    GradientStop {
                        offset: 1.0,
                        color: INNER,
                    },
                ]),
                blend: native_theme::BlendMode::default(),
            }]),
        };
        r.focus_ring.inner_stroke = Stroke::sides(
            gradient(),
            gradient(),
            gradient(),
            gradient(),
            StrokeAlign::Inside,
        );
        assert_eq!(
            super::ring_look(&r, 4.0).err(),
            Some(Unmapped("focus_ring.inner_stroke")),
            "{preset:?}: gradients alone"
        );
        r.focus_ring = ring();
        r.focus_ring.corners = Some(Corners::continuous(4.0));
        assert_eq!(
            super::ring_look(&r, 4.0)?.and_then(|look| look.corners),
            Some(iced_core::border::Radius::from(4.0)),
            "{preset:?}"
        );
        r.focus_ring.corners = Some(Corners {
            radius: CornerRadius::Concentric {
                inset: 2.0,
                min_radius: 1.0,
            },
            ..Corners::default()
        });
        assert_eq!(
            super::ring_look(&r, 4.0).err(),
            Some(Unmapped("focus_ring.corners")),
            "{preset:?}"
        );
    }
    Ok(())
}

/// FR4's ring of a part's own: 2 px of [`OUTER`], 1 px out from the part's
/// edge, the second ring 1 px of [`INNER`], unlike every preset's global
/// ring.
fn own_ring() -> std::sync::Arc<native_theme::FocusIndicator> {
    use native_theme::{FocusIndicator, FocusKind, FocusTrigger, Stroke};
    std::sync::Arc::new(FocusIndicator::new(
        FocusKind::Ring,
        Stroke::uniform(2.0, OUTER),
        Stroke::uniform(1.0, INNER),
        1.0,
        None,
        Some(FocusTrigger::Always),
    ))
}

/// FR4: where a part states its own focus ring (spec §2, `FocusIndicator`:
/// `PartStyle.focus`), [`super::part_ring_look`] is that ring round the
/// field, in place of the global one: the text field's, patched to state
/// one, in its own stroke's colour and width, a band outward from the
/// field's edge moved out by its offset, and its second ring inward from
/// that line. A part that states none keeps the global ring: the
/// multi-line field's look is [`super::ring_look`]'s.
#[cfg(feature = "widgets")]
#[test]
fn a_part_that_states_its_own_ring_draws_it_in_place_of_the_global_one() -> TestResult {
    use iced_core::{Padding, Point, Rectangle, Size};
    use native_theme::{InputRule, PartPatch, PartStated, WidgetState};

    use super::RingHomes;

    let field = Rectangle::new(Point::new(10.0, 20.0), Size::new(100.0, 30.0));
    let patch =
        ThemePatch::new().input(InputRule::new().field(PartPatch::new().focus(Some(own_ring()))));
    let mut kept = 0;
    for (preset, r) in every_preset_with(&patch) {
        let global = super::ring_look(&r, 4.0)?;
        assert_ne!(
            global.map(|look| look.color),
            Some(super::to_color(OUTER)),
            "{preset:?}: the global ring is not the part's own"
        );
        let input = r.input.field(WidgetState::FOCUSED);
        let look = super::part_ring_look(&r, &input, RingHomes::INPUT, 4.0)?
            .ok_or("the field's own ring")?;
        let (ring, _) = look.quad(field).ok_or("the ring's quad")?;
        assert_eq!(ring.bounds, field.expand(Padding::new(3.0)), "{preset:?}");
        assert_eq!(ring.border.color, super::to_color(OUTER), "{preset:?}");
        assert_eq!(ring.border.width, 2.0, "{preset:?}");
        let (inner, _) = look.inner_quad(field).ok_or("the inner ring's quad")?;
        assert_eq!(inner.bounds, field.expand(Padding::new(1.0)), "{preset:?}");
        assert_eq!(inner.border.color, super::to_color(INNER), "{preset:?}");
        assert_eq!(inner.border.width, 1.0, "{preset:?}");
        assert!(!look.keyboard_only, "{preset:?}: the own ring's trigger");

        let area = r.text_area.field(WidgetState::FOCUSED);
        if !area.stated.contains(PartStated::FOCUS) {
            kept += 1;
            assert_eq!(
                super::part_ring_look(&r, &area, RingHomes::TEXT_AREA, 4.0)?,
                global,
                "{preset:?}: the multi-line field keeps the global ring"
            );
        }
    }
    assert!(
        kept > 0,
        "no preset leaves the multi-line field's ring unstated"
    );
    Ok(())
}

/// FR4: a part whose rule states `focus` with no indicator draws none where
/// the global ring is drawn; one stated in a form iced's ring cannot draw is
/// [`Unmapped`] at the part's own home, not the global ring's.
#[cfg(feature = "widgets")]
#[test]
fn a_part_that_states_no_ring_or_one_iced_cannot_draw_draws_none() -> TestResult {
    use native_theme::{CornerRadius, Corners, FocusKind, InputRule, PartPatch, WidgetState};

    use super::RingHomes;

    let none = ThemePatch::new().input(InputRule::new().field(PartPatch::new().focus(None)));
    let mut ringed = 0;
    for (preset, r) in every_preset_with(&none) {
        if super::ring_look(&r, 4.0)?.is_some() {
            ringed += 1;
        }
        let input = r.input.field(WidgetState::FOCUSED);
        assert_eq!(
            super::part_ring_look(&r, &input, RingHomes::INPUT, 4.0)?,
            None,
            "{preset:?}"
        );
    }
    assert!(ringed > 0, "no preset states a global ring");

    let mut fill = (*own_ring()).clone();
    fill.kind = FocusKind::Fill;
    let mut concentric = (*own_ring()).clone();
    concentric.corners = Some(Corners {
        radius: CornerRadius::Concentric {
            inset: 2.0,
            min_radius: 1.0,
        },
        ..Corners::default()
    });
    for (own, home) in [
        (fill, "text_area.field(FOCUSED).focus.kind"),
        (concentric, "text_area.field(FOCUSED).focus.corners"),
    ] {
        let patch = ThemePatch::new().text_area(
            InputRule::new().field(PartPatch::new().focus(Some(std::sync::Arc::new(own)))),
        );
        for (preset, r) in every_preset_with(&patch) {
            let area = r.text_area.field(WidgetState::FOCUSED);
            assert_eq!(
                super::part_ring_look(&r, &area, RingHomes::TEXT_AREA, 4.0).err(),
                Some(Unmapped(home)),
                "{preset:?}"
            );
        }
    }
    Ok(())
}

/// FR4: a part's own ring stated for a focus that followed a key only (a
/// rule at `FOCUS_VISIBLE`) is the part's ring read at `FOCUS_VISIBLE`,
/// while the part read at `FOCUSED` keeps the ring it has without that
/// rule, the global ring where the preset states the field no ring of its
/// own, so the field draws each for its focus
/// ([`super::focus_rings_with`]).
#[cfg(feature = "widgets")]
#[test]
fn a_ring_stated_at_focus_visible_is_the_ring_of_a_focus_that_followed_a_key() -> TestResult {
    use native_theme::{InputRule, PartPatch, WidgetState};

    use super::RingHomes;

    let patch = ThemePatch::new().input(
        InputRule::new()
            .states(WidgetState::FOCUS_VISIBLE)
            .field(PartPatch::new().focus(Some(own_ring()))),
    );
    let mut global = 0;
    for ((preset, r), (_, plain)) in every_preset_with(&patch).into_iter().zip(every_preset()) {
        let look = |state| super::part_ring_look(&r, &r.input.field(state), RingHomes::INPUT, 4.0);
        assert_eq!(
            look(WidgetState::FOCUS_VISIBLE)?.map(|look| look.color),
            Some(super::to_color(OUTER)),
            "{preset:?}: the key focus's ring"
        );
        let without = super::part_ring_look(
            &plain,
            &plain.input.field(WidgetState::FOCUSED),
            RingHomes::INPUT,
            4.0,
        )?;
        assert_eq!(
            look(WidgetState::FOCUSED)?,
            without,
            "{preset:?}: another focus's ring"
        );
        if without == super::ring_look(&r, 4.0)? {
            global += 1;
        }
    }
    assert!(global > 0, "no preset's field keeps the global ring");
    Ok(())
}

/// Each form of a stated radius as the one-radius read and the per-corner
/// read take it: a continuous curve drawn as the circular corner of its
/// radius (spec §10, rule 2), a pill as the radius iced clamps to half the
/// shorter side, per-corner radii corner by corner, and as one radius only
/// where the four are one; a concentric radius, which needs the container's,
/// in neither.
#[cfg(feature = "widgets")]
#[test]
fn every_radius_form_is_read_as_iced_rounds_it() -> TestResult {
    use iced_core::border::Radius;
    use native_theme::{CornerRadius, Corners, PartStated, PartStyle};

    use super::borders::part_radii;

    let part = |corners: Corners| {
        let mut part = PartStyle::default();
        part.corners = corners;
        part.stated |= PartStated::CORNERS;
        part
    };
    let per_corner = |top_left, top_right, bottom_right, bottom_left| Corners {
        radius: CornerRadius::PerCorner {
            top_left,
            top_right,
            bottom_right,
            bottom_left,
        },
        ..Corners::default()
    };
    let continuous = part(Corners::continuous(4.0));
    assert_eq!(super::radius_of(&continuous), Some(4.0));
    assert_eq!(part_radii(&continuous, "h")?, Radius::from(4.0));
    let pill = part(Corners::pill());
    assert_eq!(
        super::radius_of(&pill),
        Some(crate::toolkit::styles::pill().top_left)
    );
    assert_eq!(part_radii(&pill, "h")?, crate::toolkit::styles::pill());
    let same = part(per_corner(3.0, 3.0, 3.0, 3.0));
    assert_eq!(super::radius_of(&same), Some(3.0));
    let differ = part(per_corner(1.0, 2.0, 3.0, 4.0));
    assert_eq!(super::radius_of(&differ), None);
    assert_eq!(
        part_radii(&differ, "h")?,
        Radius {
            top_left: 1.0,
            top_right: 2.0,
            bottom_right: 3.0,
            bottom_left: 4.0,
        }
    );
    let concentric = part(Corners {
        radius: CornerRadius::Concentric {
            inset: 2.0,
            min_radius: 1.0,
        },
        ..Corners::default()
    });
    assert_eq!(super::radius_of(&concentric), None);
    assert_eq!(part_radii(&concentric, "h").err(), Some(Unmapped("h")));
    assert_eq!(
        part_radii(&PartStyle::default(), "h").err(),
        Some(Unmapped("h"))
    );
    Ok(())
}

/// A switch whose theme states no unchecked thumb diameter draws iced's own
/// toggler's thumb in its track, not the checked thumb's: a 20 track insets
/// iced's thumb by `(0.1 * 20).round()` on each side (iced_widget 0.14.2
/// `src/toggler.rs:444-455`, `:611`); every preset states both.
#[cfg(feature = "widgets")]
#[test]
fn an_unstated_unchecked_thumb_is_iceds_own() {
    let track = [Some(40.0), Some(20.0)];
    let on = [Some(18.0), Some(18.0)];
    let look = super::switch_look_of(track, on, [None, Some(12.0)]);
    assert_eq!(
        (look.thumb_diameter, look.unchecked_thumb_diameter),
        (18.0, 16.0)
    );
    let look = super::switch_look_of(track, on, [Some(12.0), None]);
    assert_eq!(
        (look.thumb_diameter, look.unchecked_thumb_diameter),
        (18.0, 12.0)
    );
    for (preset, r) in every_preset() {
        let [off, _] = r.switch.thumb(native_theme::WidgetState::NONE).min_size;
        assert_eq!(
            Some(super::switch_look(&r).unchecked_thumb_diameter),
            off,
            "{preset:?}"
        );
    }
}

/// A radio whose theme states no circle width is laid out at iced's own
/// size (`Radio::DEFAULT_SIZE`), its dot's seat too; a stated width is its
/// size.
#[cfg(feature = "widgets")]
#[test]
fn a_radio_of_no_stated_width_is_iceds_own_size() -> TestResult {
    use iced_core::{Element, Size, Theme, layout, widget::Tree};

    type Radio<'a> = iced_widget::Radio<'a, (), Theme, ()>;
    let gap = 6.0;
    let laid_out = |look: crate::RadioLook| -> (f32, Vec<f32>) {
        let mut element: Element<'_, (), Theme, ()> = crate::radio_from(
            look,
            iced_widget::radio::default,
            iced_widget::radio("", 1_u8, None, |_| ()),
            false,
        );
        let mut tree = Tree::new(&element);
        let node = element.as_widget_mut().layout(
            &mut tree,
            &(),
            &layout::Limits::new(Size::ZERO, Size::new(500.0, 100.0)),
        );
        (
            node.size().width,
            node.children().iter().map(|c| c.size().width).collect(),
        )
    };
    let own = Radio::DEFAULT_SIZE;
    let unstated = crate::RadioLook {
        width: None,
        label_gap: gap,
        dot: None,
    };
    assert_eq!(laid_out(unstated).0, own + gap);
    assert_eq!(
        laid_out(crate::RadioLook {
            width: Some(20.0),
            ..unstated
        })
        .0,
        20.0 + gap
    );
    let dotted = laid_out(crate::RadioLook {
        dot: Some((own / 2.0, iced_core::Color::BLACK)),
        ..unstated
    });
    assert_eq!(dotted, (own + gap, vec![own + gap, own]));
    for (preset, r) in every_preset() {
        assert!(super::radio_look(&r)?.width.is_some(), "{preset:?}");
    }
    Ok(())
}

/// A focus indicator that is not a ring is `Unmapped` at `focus_ring.kind` where the ring is
/// mapped (`ring_look`), and nowhere else: the text input and the text editor draw no ring
/// (`focus_ring` paints it over them), so their styles do not read the indicator.
#[cfg(feature = "widgets")]
#[test]
fn a_focus_indicator_that_is_not_a_ring_is_unmapped_at_the_ring_alone() -> TestResult {
    use native_theme::FocusKind;

    for (preset, mut r) in every_preset() {
        assert!(super::ring_look(&r, 4.0).is_ok(), "{preset:?}");
        for kind in [FocusKind::Fill, FocusKind::Underline] {
            r.focus_ring.kind = kind;
            assert_eq!(
                super::ring_look(&r, 4.0).err(),
                Some(Unmapped("focus_ring.kind")),
                "{preset:?} {kind:?}"
            );
            assert!(super::styles::text_input(&r).is_ok(), "{preset:?} {kind:?}");
            assert!(
                super::styles::text_editor(&r).is_ok(),
                "{preset:?} {kind:?}"
            );
        }
    }
    Ok(())
}

/// A radio whose circle states no width is iced's own size, the check box's stated width
/// notwithstanding: 0.7.2's fallback to the check box is the table of homes', not the
/// mapping's.
#[cfg(feature = "widgets")]
#[test]
fn a_radio_of_no_stated_width_takes_not_the_check_boxs() -> TestResult {
    use native_theme::WidgetState;

    for (preset, r) in every_preset() {
        let [checkbox, _] = r.checkbox.indicator(WidgetState::NONE).min_size;
        assert!(checkbox.is_some(), "{preset:?}: the check box's width");
        let mut circle = r.radio.indicator(WidgetState::NONE);
        circle.min_size = [None, None];
        assert_eq!(super::radio_look_of(&r, &circle)?.width, None, "{preset:?}");
    }
    Ok(())
}

/// `radio_look` reads the radio's own resting circle: the width a rule states for
/// `radio.indicator`, not the check box's.
#[cfg(feature = "widgets")]
#[test]
fn the_radio_look_reads_the_radios_own_circle() -> TestResult {
    use native_theme::WidgetState;

    let patch = ThemePatch::from_toml("[[widgets.radio.rules]]\nindicator.min_size = [23, 23]\n")?;
    for (preset, r) in every_preset_with(&patch) {
        let [checkbox, _] = r.checkbox.indicator(WidgetState::NONE).min_size;
        assert_ne!(checkbox, Some(23.0), "{preset:?}");
        assert_eq!(super::radio_look(&r)?.width, Some(23.0), "{preset:?}");
    }
    Ok(())
}

/// A chevron the theme states no size for widens no padding and sizes no
/// handle: the drop-down's right side stays the theme's, and the handle is
/// at the size iced gives its own (`Icon::size` `None`).
#[cfg(feature = "widgets")]
#[test]
fn a_chevron_of_no_stated_size_widens_nothing_and_sizes_no_handle() -> TestResult {
    use iced_widget::pick_list::Handle;

    let size = |handle: Handle<iced_core::Font>| match handle {
        Handle::Static(icon) => Some(icon.size),
        _ => None,
    };
    let r = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
    let chevron = super::chevron_size(&r).ok_or("kde-breeze states its chevron's size")?;
    let column = r
        .combo_box
        .arrow_area_width
        .ok_or("kde-breeze states the chevron's column")?;
    let widened = super::combo_box_padding(&r)?;
    let unwidened = super::combo_box_padding_with(&r, None)?;
    let margin = crate::arrow_column_margin(column, chevron);
    assert!(margin > 0.0);
    // The widened side counts from `combo_box.arrow_inset` (K250's 1), the
    // unwidened one from the field's own padding and 1.001 line.
    let inset = r
        .combo_box
        .arrow_inset
        .ok_or("kde-breeze states the arrow's inset")?;
    assert_eq!(widened, unwidened.right(inset + margin));
    assert_eq!(size(crate::handle_at::<()>(None)), Some(None));
    assert_eq!(
        size(super::pick_list_handle::<()>(&r)),
        Some(Some(iced_core::Pixels(chevron)))
    );
    Ok(())
}

/// A flare radius that is not positive and finite draws no flares, whatever
/// the theme states for the tab; a stroke per side `Stroke::prevailing`
/// does not reduce outlines the flares 0 wide, with no strip (spec I2).
#[cfg(feature = "widgets")]
#[test]
fn a_flare_radius_that_is_not_positive_and_finite_draws_none() -> TestResult {
    use native_theme::{PartPatch, TabRule};

    let patch = ThemePatch::new().tab(TabRule::new().tab(PartPatch::new().stroke(two_and_two())));
    for (preset, mut r) in every_preset_with(&patch) {
        r.tab.active_outward_corner_radius = Some(4.0);
        let look = super::tab_flares_look(&r, true)?.ok_or("a radius of 4 draws flares")?;
        assert_eq!(look.width, 0.0, "{preset:?}");
        assert!(!look.strip, "{preset:?}");
        for radius in [
            None,
            Some(0.0),
            Some(-1.0),
            Some(f32::NAN),
            Some(f32::INFINITY),
        ] {
            r.tab.active_outward_corner_radius = radius;
            assert_eq!(
                super::tab_flares_look(&r, true)?,
                None,
                "{preset:?} {radius:?}"
            );
        }
    }
    Ok(())
}

/// A solid side 1 wide in `color`.
fn solid_side(color: Color) -> native_theme::StrokeSide {
    native_theme::StrokeSide {
        width: 1.0,
        paint: native_theme::Paint::Solid(color),
    }
}

/// A per-side stroke 1 wide `Stroke::prevailing` reduces: [`OUTER`] on three
/// sides, [`INNER`] on the bottom.
fn three_and_one() -> native_theme::Stroke {
    native_theme::Stroke::sides(
        solid_side(OUTER),
        solid_side(OUTER),
        solid_side(INNER),
        solid_side(OUTER),
        native_theme::StrokeAlign::Inside,
    )
}

/// A per-side stroke 1 wide `Stroke::prevailing` does not reduce: [`OUTER`]
/// on the top and the bottom, [`INNER`] on the right and the left.
fn two_and_two() -> native_theme::Stroke {
    native_theme::Stroke::sides(
        solid_side(OUTER),
        solid_side(INNER),
        solid_side(OUTER),
        solid_side(INNER),
        native_theme::StrokeAlign::Inside,
    )
}

/// A button body's stroke stated 3 + 1 is drawn as the uniform stroke of the
/// three sides' colour (spec §10, rule 2): on every preset and scheme,
/// `styles::button` gives in every status what it gives for a uniform
/// stroke of that colour, width and alignment, and the part reads give that
/// colour and width; a 2 + 2, which iced's one border cannot draw, is the
/// border of width 0 a stroke stated as none gives, with the stated corners
/// (spec I2).
#[cfg(feature = "widgets")]
#[test]
fn a_three_and_one_stroke_draws_as_its_prevailing_colour() -> TestResult {
    use iced_core::theme::Theme as IcedTheme;
    use iced_widget::button::Status;
    use native_theme::{ButtonRule, PartPatch, Stroke, StrokeAlign, WidgetState};

    let body =
        |stroke| ThemePatch::new().button(ButtonRule::new().body(PartPatch::new().stroke(stroke)));
    let uniform = every_preset_with(&body(Stroke::uniform_aligned(
        1.0,
        OUTER,
        StrokeAlign::Inside,
    )));
    let reduced = every_preset_with(&body(three_and_one()));
    let unreduced = every_preset_with(&body(two_and_two()));
    let none = every_preset_with(&body(Stroke::None));
    for ((((preset, stated), (_, r)), (_, per_side)), (_, no_stroke)) in
        uniform.iter().zip(&reduced).zip(&unreduced).zip(&none)
    {
        let (drawn, expected) = (super::styles::button(r)?, super::styles::button(stated)?);
        let (unreducible, no_line) = (
            super::styles::button(per_side)?,
            super::styles::button(no_stroke)?,
        );
        for status in [
            Status::Active,
            Status::Hovered,
            Status::Pressed,
            Status::Disabled,
        ] {
            assert_eq!(
                drawn(&IcedTheme::Light, status),
                expected(&IcedTheme::Light, status),
                "{preset:?} {status:?}"
            );
            let border = unreducible(&IcedTheme::Light, status).border;
            assert_eq!(
                border,
                no_line(&IcedTheme::Light, status).border,
                "{preset:?} {status:?}"
            );
            assert_eq!(border.width, 0.0, "{preset:?} {status:?}");
        }
        let part = r.button.body(WidgetState::NONE);
        assert_eq!(
            super::stroke_color_of(&part),
            Some(super::to_color(OUTER)),
            "{preset:?}"
        );
        assert_eq!(super::stroke_width_of(&part), Some(1.0), "{preset:?}");
        assert_eq!(
            super::stroke_width_of(&per_side.button.body(WidgetState::NONE)),
            Some(0.0)
        );
        assert_eq!(
            super::stroke_color_of(&per_side.button.body(WidgetState::NONE)),
            None
        );
    }
    Ok(())
}

/// A checked toolbar button on either macOS preset is filled with the
/// checked fills the preset states, the toolbar-bezel button's as an on
/// toggle (os-probe run 45634379188, toolbar states sheet,
/// `*.{normal,hovered,pressed}.toolbar_toggle_on` `fill`): at rest
/// `toolbar.button(CHECKED).fill`, macos-monterey #dfdfdf / #414141,
/// macos-tahoe the accent, #007aff; hovered `toolbar.button(CHECKED |
/// HOVER)`'s, macos-monterey #c6c6c6 / #5a5a5a, macos-tahoe #006df2 /
/// #148eff; pressed `toolbar.button(CHECKED | PRESSED)`'s, macos-monterey
/// #b9b9b9 / #676767, macos-tahoe #0061e6 / #239dff; macos-golden-gate the
/// accent, #0070f5 / #148eff and #0066eb / #148eff
/// (measured/macos-rows.md MAC-57.20). An unstated checked
/// fill is the primary button's in the same status (spec §10, rule 0a),
/// which on macos-tahoe is the same accent at rest: there the hovered and
/// pressed fills tell the stated fill from the primary button's.
#[cfg(feature = "widgets")]
#[test]
fn a_checked_macos_toolbar_button_takes_the_stated_checked_fill() -> TestResult {
    use iced_core::Background;
    use iced_core::theme::Theme as IcedTheme;
    use iced_widget::button::Status;
    let opaque = |[r, g, b]: [u8; 3]| {
        Some(Background::Color(super::to_color(Color::from_srgb8(
            r,
            g,
            b,
            u8::MAX,
        ))))
    };
    for (preset, light, dark) in [
        (
            Preset::MacosMonterey,
            [[0xdf, 0xdf, 0xdf], [0xc6, 0xc6, 0xc6], [0xb9, 0xb9, 0xb9]],
            [[0x41, 0x41, 0x41], [0x5a, 0x5a, 0x5a], [0x67, 0x67, 0x67]],
        ),
        (
            Preset::MacosTahoe,
            [[0x00, 0x7a, 0xff], [0x00, 0x6d, 0xf2], [0x00, 0x61, 0xe6]],
            [[0x00, 0x7a, 0xff], [0x14, 0x8e, 0xff], [0x23, 0x9d, 0xff]],
        ),
        (
            Preset::MacosGoldenGate,
            [[0x00, 0x7a, 0xff], [0x00, 0x70, 0xf5], [0x00, 0x66, 0xeb]],
            [[0x00, 0x7a, 0xff], [0x14, 0x8e, 0xff], [0x14, 0x8e, 0xff]],
        ),
    ] {
        for (ctx, fills) in [(ThemeContext::light(), light), (ThemeContext::dark(), dark)] {
            let theme = Theme::preset(preset).resolve(&ctx);
            let style = super::styles::toolbar_button(&theme, true)?;
            let primary = super::styles::button_primary(&theme)?;
            for (status, fill) in [Status::Active, Status::Hovered, Status::Pressed]
                .into_iter()
                .zip(fills)
            {
                let drawn = style(&IcedTheme::Light, status).background;
                assert_eq!(
                    drawn,
                    opaque(fill),
                    "{preset:?} {:?} {status:?}",
                    ctx.scheme
                );
                if status != Status::Active {
                    assert_ne!(
                        drawn,
                        primary(&IcedTheme::Light, status).background,
                        "{preset:?} {:?} {status:?}",
                        ctx.scheme
                    );
                }
            }
        }
    }
    Ok(())
}

/// A checked toolbar button on macos-monterey is lettered in the checked
/// labels the preset states, the toolbar-bezel button's as an on toggle
/// (os-probe run 45634379188, toolbar states sheet,
/// `*.{normal,hovered,pressed}.toolbar_toggle_on` `label`):
/// `toolbar.button_label(CHECKED).color` at rest, #424242 / #ececec;
/// `(CHECKED | HOVER)`'s hovered, #343434 / #efefef; `(CHECKED | PRESSED)`'s
/// pressed, #343434 / #f0f0f0.
#[cfg(feature = "widgets")]
#[test]
fn a_checked_macos_toolbar_button_takes_the_stated_checked_labels() -> TestResult {
    use iced_core::theme::Theme as IcedTheme;
    use iced_widget::button::Status;
    for (ctx, labels) in [
        (
            ThemeContext::light(),
            [[0x42, 0x42, 0x42], [0x34, 0x34, 0x34], [0x34, 0x34, 0x34]],
        ),
        (
            ThemeContext::dark(),
            [[0xec, 0xec, 0xec], [0xef, 0xef, 0xef], [0xf0, 0xf0, 0xf0]],
        ),
    ] {
        let theme = Theme::preset(Preset::MacosMonterey).resolve(&ctx);
        let style = super::styles::toolbar_button(&theme, true)?;
        for (status, [r, g, b]) in [Status::Active, Status::Hovered, Status::Pressed]
            .into_iter()
            .zip(labels)
        {
            assert_eq!(
                style(&IcedTheme::Light, status).text_color,
                super::to_color(Color::from_srgb8(r, g, b, u8::MAX)),
                "{:?} {status:?}",
                ctx.scheme
            );
        }
    }
    Ok(())
}

/// A toolbar button that is off is filled at rest and disabled with the
/// fill the theme states for the state: on macos-tahoe the rest capsule,
/// `toolbar.button(NONE).fill` and `(DISABLED)`'s, #ffffff / #252525
/// (os-probe run 45634379188, macOS 26, toolbar states sheet,
/// `*.normal.toolbar_button`, `*.normal.toolbar_button_disabled` `fill`);
/// on macos-monterey, which states none at rest and none disabled, no fill.
#[cfg(feature = "widgets")]
#[test]
fn a_macos_toolbar_button_takes_the_stated_rest_and_disabled_fill() -> TestResult {
    use iced_core::Background;
    use iced_core::theme::Theme as IcedTheme;
    use iced_widget::button::Status;
    let transparent = Some(Background::Color(iced_core::Color::TRANSPARENT));
    let opaque = |[r, g, b]: [u8; 3]| {
        Some(Background::Color(super::to_color(Color::from_srgb8(
            r,
            g,
            b,
            u8::MAX,
        ))))
    };
    for (preset, light, dark) in [
        (Preset::MacosMonterey, transparent, transparent),
        (
            Preset::MacosTahoe,
            opaque([0xff, 0xff, 0xff]),
            opaque([0x25, 0x25, 0x25]),
        ),
    ] {
        for (ctx, fill) in [(ThemeContext::light(), light), (ThemeContext::dark(), dark)] {
            let theme = Theme::preset(preset).resolve(&ctx);
            let style = super::styles::toolbar_button(&theme, false)?;
            for status in [Status::Active, Status::Disabled] {
                assert_eq!(
                    style(&IcedTheme::Light, status).background,
                    fill,
                    "{preset:?} {:?} {status:?}",
                    ctx.scheme
                );
            }
        }
    }
    Ok(())
}

/// The iced theme's light/dark flag (`Extended::is_dark`, which iced uses
/// for the window title bar) is the scheme the theme was resolved in, on
/// every preset; a dark theme given the light scheme's window background is
/// still dark, where iced's lightness test of the background would call it
/// light.
#[test]
fn the_iced_themes_is_dark_is_the_resolved_scheme() -> TestResult {
    use native_theme::Scheme;

    for (preset, r) in every_preset() {
        assert_eq!(
            super::to_theme(&r)?.extended_palette().is_dark,
            r.context.scheme == Scheme::Dark,
            "{preset:?} {:?}",
            r.context.scheme
        );
    }
    for &preset in Preset::ALL {
        let light = Theme::preset(preset).resolve(&ThemeContext::light());
        let mut dark = Theme::preset(preset).resolve(&ThemeContext::dark());
        dark.colors.window.background = light.colors.window.background;
        let theme = super::to_theme(&dark)?;
        assert!(
            !iced_core::theme::palette::is_dark(theme.palette().background),
            "{preset:?}: precondition, iced's test calls the background light"
        );
        assert!(theme.extended_palette().is_dark, "{preset:?}");
    }
    Ok(())
}

/// The palette's six colours are the theme's: the window's background and
/// foreground, the accent's, success's, warning's and error's fills, on
/// every preset.
#[test]
fn the_palette_maps_its_six_colours_from_the_theme() -> TestResult {
    for (preset, r) in every_preset() {
        let c = &r.colors;
        let palette = super::to_theme(&r)?.palette();
        let window = |colour: Option<Color>| colour.map(super::to_color);
        assert_eq!(
            (Some(palette.background), Some(palette.text)),
            (window(c.window.background), window(c.window.foreground)),
            "{preset:?}"
        );
        assert_eq!(
            [
                palette.primary,
                palette.success,
                palette.warning,
                palette.danger
            ],
            [c.accent.fill, c.success.fill, c.warning.fill, c.error.fill].map(super::to_color),
            "{preset:?}"
        );
    }
    Ok(())
}

/// The extended palette carries the overrides, not iced's generated
/// values: the secondary family's base, on every preset.
#[test]
fn the_extended_palettes_overrides_take_effect() -> TestResult {
    for (preset, r) in every_preset() {
        let theme = super::to_theme(&r)?;
        let generated = iced_core::theme::palette::Extended::generate(theme.palette());
        assert_ne!(
            theme.extended_palette().secondary.base.color,
            generated.secondary.base.color,
            "{preset:?}: secondary.base.color is overridden, not generated"
        );
    }
    Ok(())
}

/// The text on a warning fill is the one iced pairs with it where the
/// theme states no `colors.warning.foreground`, and the stated one where it
/// does.
#[test]
fn warning_text_is_iceds_pair_where_unstated() -> TestResult {
    use native_theme::{ColorPatch, StatusPatch};
    let r = native_theme::Theme::preset(native_theme::Preset::KdeBreeze)
        .resolve(&native_theme::ThemeContext::light());
    let pair = super::to_theme(&r)?.extended_palette().warning.base.text;
    assert_eq!(super::warning_text_color(&r), pair);
    assert_ne!(
        pair,
        super::to_color(r.colors.warning.foreground),
        "the model's default must differ from iced's pair, or this proves nothing"
    );
    let stated = native_theme::Color::new(0.2, 0.4, 0.6, 1.0);
    let r = native_theme::Theme::preset(native_theme::Preset::KdeBreeze)
        .with_patch(
            native_theme::ThemePatch::new()
                .color_overrides(ColorPatch::new().warning(StatusPatch::new().foreground(stated))),
        )
        .resolve(&native_theme::ThemeContext::light());
    assert_eq!(super::warning_text_color(&r), super::to_color(stated));
    Ok(())
}

/// The accessors give concrete values on every preset: a positive corner
/// radius and a large one no smaller, a positive groove width, a visible
/// border, focus ring, selection, info text and warning text colour, a link
/// and an info colour that are not black, a disabled opacity in (0, 1],
/// positive small and toolbar icon sizes where stated (each stated by some
/// preset), a positive caption
/// size, named families, positive sizes, CSS weights and a line height
/// multiplier between 0 and 5.
#[test]
fn the_accessors_give_concrete_values() -> TestResult {
    let lit = |c: iced_core::Color| c.r > 0.0 || c.g > 0.0 || c.b > 0.0;
    let (mut small_stated, mut toolbar_stated) = (0, 0);
    for (preset, r) in every_preset() {
        let radius = super::border_corner_radius(&r);
        assert!(radius > 0.0, "{preset:?} radius {radius}");
        assert!(
            super::border_corner_radius_lg(&r) >= radius,
            "{preset:?} radius_lg"
        );
        assert!(super::scrollbar_groove_width(&r)? > 0.0, "{preset:?}");
        for (what, c) in [
            ("border", super::border_color(&r)?),
            ("focus ring", super::focus_ring_color(&r)),
            ("selection", super::selection_background(&r)),
            ("info text", super::info_text_color(&r)),
            ("warning text", super::warning_text_color(&r)),
        ] {
            assert!(c.a > 0.0, "{preset:?} {what} {c:?}");
        }
        assert!(lit(super::link_color(&r)), "{preset:?} link");
        assert!(lit(super::info_color(&r)), "{preset:?} info");
        let o = super::disabled_opacity(&r);
        assert!(o > 0.0 && o <= 1.0, "{preset:?} disabled opacity {o}");
        let sizes = super::icon_sizes(&r);
        small_stated += usize::from(sizes.small.is_some());
        toolbar_stated += usize::from(sizes.toolbar.is_some());
        for size in [sizes.small, sizes.toolbar].into_iter().flatten() {
            assert!(size > 0.0, "{preset:?} icon size {size}");
        }
        assert!(super::text_scale(&r).caption.size_px > 0.0, "{preset:?}");
        assert!(!super::font_family(&r).is_empty(), "{preset:?}");
        assert!(!super::mono_font_family(&r).is_empty(), "{preset:?}");
        assert!(super::font_size(&r) > 0.0, "{preset:?}");
        assert!(super::mono_font_size(&r) > 0.0, "{preset:?}");
        for w in [super::font_weight(&r)?, super::mono_font_weight(&r)?] {
            assert!((100..=900).contains(&w), "{preset:?} weight {w}");
        }
        let lh = super::line_height(&r);
        assert!(lh > 0.0 && lh < 5.0, "{preset:?} line height {lh}");
    }
    assert!(
        small_stated > 0 && toolbar_stated > 0,
        "some preset states each icon size: small {small_stated}, toolbar {toolbar_stated}"
    );
    Ok(())
}

/// `tooltip_show_delay` is `timings.tooltip_show_ms` as a `Duration` and
/// `list_header_height` is `list.header(NONE).min_size[1]`, each `None`
/// where the theme states none.
#[test]
fn the_delay_and_header_height_accessors_return_their_leaves() {
    for (preset, delay, header) in [
        (Preset::KdeBreeze, Some(700_u64), None),
        (Preset::Adwaita, Some(500), Some(30.0_f32)),
        (Preset::Material3, Some(0), Some(56.0)),
        (Preset::Ios13, None, None),
    ] {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let r = Theme::preset(preset).resolve(&ctx);
            assert_eq!(
                super::tooltip_show_delay(&r),
                delay.map(std::time::Duration::from_millis),
                "{preset:?} {:?}",
                ctx.scheme
            );
            assert_eq!(
                super::list_header_height(&r),
                header,
                "{preset:?} {:?}",
                ctx.scheme
            );
        }
    }
}

/// The dialog helpers return a dialog's values: the bounds stated here,
/// adwaita's button gap and order, and the title's colour
/// `dialog.title.color`.
#[test]
fn the_dialog_helpers_return_their_leaves() -> TestResult {
    let mut r = Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    r.dialog.panel.min_size = [Some(300.0), Some(140.0)];
    r.dialog.panel.max_size = [Some(372.0), Some(600.0)];
    assert_eq!(super::dialog_max_width(&r), Some(372.0));
    assert_eq!(super::dialog_max_height(&r), Some(600.0));
    assert_eq!(super::dialog_min_height(&r), Some(140.0));
    assert_eq!(super::dialog_min_width(&r), Some(300.0));
    assert_eq!(super::dialog_button_gap(&r), 12.0);
    assert_eq!(
        super::dialog_button_order(&r)?,
        native_theme::DialogButtonOrder::PrimaryRight
    );
    assert_eq!(
        Some(super::dialog_title_font_color(&r)?),
        super::text_color_of(&r.dialog.title)
    );
    Ok(())
}

/// The toolbar helpers return the stated values: windows-11's outer
/// height and gap as stated and its rule 0 wide, kde-breeze's 0 wide, its
/// bar stating no line (the window's tools area draws it, core round 68,
/// K950), macos-tahoe's, whose bar states none, 0 wide as iced's border,
/// and `None` for the height adwaita does not state.
#[test]
fn the_toolbar_helpers_return_their_leaves() -> TestResult {
    let r = Theme::preset(Preset::Windows11).resolve(&ThemeContext::light());
    assert_eq!(super::toolbar_bar_height(&r), Some(48.0));
    assert_eq!(super::toolbar_item_gap(&r), Some(0.0));
    assert_eq!(super::toolbar_border_line_width(&r)?, 0.0);
    let breeze = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
    let bar = breeze.toolbar.bar(native_theme::WidgetState::NONE);
    assert!(bar.stated.contains(native_theme::PartStated::STROKE));
    assert_eq!(super::toolbar_border_line_width(&breeze)?, 0.0);
    let tahoe = Theme::preset(Preset::MacosTahoe).resolve(&ThemeContext::light());
    let bar = tahoe.toolbar.bar(native_theme::WidgetState::NONE);
    assert!(!bar.stated.contains(native_theme::PartStated::STROKE));
    assert_eq!(super::toolbar_border_line_width(&tahoe)?, 0.0);
    let adwaita = Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    assert_eq!(super::toolbar_bar_height(&adwaita), None);
    Ok(())
}

/// The rule under a toolbar is the bar's bottom line (spec I2): of a stroke
/// per side `Stroke::prevailing` does not reduce, `toolbar_border_line_width`
/// is the bottom side's width and `styles::toolbar_rule` its colour, and
/// `styles::toolbar` draws no border; a stroke with no bottom side is no
/// rule, 0 wide and transparent; one line all round, and a 3 + 1 stroke in
/// its prevailing colour, is `styles::toolbar`'s border, its width and
/// colour, and no rule.
#[cfg(feature = "widgets")]
#[test]
fn the_toolbar_rule_is_the_bars_bottom_side() -> TestResult {
    use iced_core::theme::Theme as IcedTheme;
    use native_theme::{Paint, PartPatch, Stroke, StrokeAlign, StrokeSide, ToolbarRule};

    let side = |width: f32, color: Option<Color>| StrokeSide {
        width,
        paint: color.map_or(Paint::None, Paint::Solid),
    };
    let bar =
        |stroke| ThemePatch::new().toolbar(ToolbarRule::new().bar(PartPatch::new().stroke(stroke)));
    let bottom_only = Stroke::sides(
        side(0.0, None),
        side(0.0, None),
        side(2.0, Some(INNER)),
        side(0.0, None),
        StrokeAlign::Inside,
    );
    let top_only = Stroke::sides(
        side(1.0, Some(OUTER)),
        side(0.0, None),
        side(0.0, None),
        side(0.0, None),
        StrokeAlign::Inside,
    );
    let all_round = Stroke::uniform(2.0, INNER);
    let none = iced_core::Color::TRANSPARENT;
    for (stroke, width, color, framed) in [
        (bottom_only, 2.0, super::to_color(INNER), None),
        (two_and_two(), 1.0, super::to_color(OUTER), None),
        (
            three_and_one(),
            0.0,
            none,
            Some((1.0, super::to_color(OUTER))),
        ),
        (top_only, 0.0, none, None),
        (all_round, 0.0, none, Some((2.0, super::to_color(INNER)))),
    ] {
        for (preset, r) in every_preset_with(&bar(stroke.clone())) {
            assert_eq!(super::toolbar_border_line_width(&r)?, width, "{preset:?}");
            assert_eq!(
                super::styles::toolbar_rule(&r)?(&IcedTheme::Light).color,
                color,
                "{preset:?}"
            );
            // One line all round, or one a stroke per side reduces to, is
            // the container's border, any other stroke per side none.
            let border = super::styles::toolbar(&r)?(&IcedTheme::Light).border;
            let want = framed.unwrap_or((0.0, iced_core::Border::default().color));
            assert_eq!((border.width, border.color), want, "{preset:?}");
        }
    }
    Ok(())
}

/// The arrow is `expander.arrow(NONE).color` where the theme states one,
/// and the header label's colour where it does not, on every preset. A patch
/// cannot take a stated colour away, so a preset that states none is all
/// that shows the second case.
#[test]
fn expander_arrow_color_is_the_stated_one_or_the_labels() -> TestResult {
    use native_theme::{IconStated, WidgetState};
    for (preset, r) in every_preset() {
        let arrow = r.expander.arrow(WidgetState::NONE);
        let want = if arrow.stated.contains(IconStated::COLOR) {
            Some(super::to_color(arrow.color))
        } else {
            super::text_color_of(&r.expander.header_label(WidgetState::NONE))
        };
        assert_eq!(Some(super::expander_arrow_color(&r)?), want, "{preset:?}");
    }
    Ok(())
}

/// The drop-down's handle is iced's own chevron glyph, at the theme's
/// arrow size: kde-breeze's 10px, Breeze's `ArrowSize`.
#[cfg(feature = "widgets")]
#[test]
fn the_pick_list_handle_is_a_chevron_at_the_arrow_size() -> TestResult {
    use iced_core::text::Renderer as _;
    let r = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
    assert_eq!(super::chevron_size(&r), Some(10.0));
    let handle = super::pick_list_handle::<iced_widget::Renderer>(&r);
    let iced_widget::pick_list::Handle::Static(icon) = handle else {
        return Err(format!("a static handle, not iced's filled Arrow: {handle:?}").into());
    };
    assert_eq!(icon.code_point, iced_widget::Renderer::SCROLL_DOWN_ICON);
    assert_ne!(icon.code_point, iced_widget::Renderer::ARROW_DOWN_ICON);
    assert_eq!(icon.font, iced_widget::Renderer::ICON_FONT);
    assert_eq!(icon.size, Some(iced_core::Pixels(10.0)));
    Ok(())
}

/// iced's `Palette` has six colours. If upstream adds more, this test fails
/// so that `to_palette` is updated.
#[test]
fn palette_field_count_tripwire() {
    let field_count =
        std::mem::size_of::<iced_core::theme::Palette>() / std::mem::size_of::<iced_core::Color>();
    assert_eq!(
        field_count, 6,
        "iced Palette field count changed from 6 to {field_count} -- update to_palette()"
    );
}

/// `part` stating its padding on two sides (top 0, left 7) and not on the
/// other two, with a stroke 2 wide.
#[cfg(feature = "widgets")]
fn partly_stated(mut part: native_theme::PartStyle) -> native_theme::PartStyle {
    use native_theme::PartStated;

    part.stated = part
        .stated
        .union(PartStated::PADDING_TOP | PartStated::PADDING_LEFT | PartStated::STROKE)
        .difference(PartStated::PADDING_RIGHT | PartStated::PADDING_BOTTOM);
    part.padding.top = 0.0;
    part.padding.left = 7.0;
    part.stroke = native_theme::Stroke::uniform(2.0, Color::rgb(0.0, 0.0, 0.0));
    part
}

/// Each widget's padding fills the sides the theme leaves unstated from
/// iced's own default for that widget, and holds a stated side, a stated
/// zero too, inside the border.
#[cfg(feature = "widgets")]
#[test]
fn a_padding_fills_unstated_sides_from_iceds_default() -> TestResult {
    use native_theme::{InputQuery, WidgetState};

    let r = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
    let input = InputQuery::from(WidgetState::NONE);
    for (what, part, default) in [
        (
            "button",
            r.button.body(WidgetState::NONE),
            iced_widget::button::DEFAULT_PADDING,
        ),
        (
            "input",
            r.input.field(input),
            iced_widget::text_input::DEFAULT_PADDING,
        ),
        (
            "text area",
            r.text_area.field(input),
            iced_core::Padding::new(crate::TEXT_EDITOR_PADDING),
        ),
        (
            "combo box",
            r.combo_box.field(WidgetState::NONE),
            iced_widget::button::DEFAULT_PADDING,
        ),
    ] {
        let pad = super::padding_inside(&partly_stated(part), default);
        assert_eq!(pad.top, 2.0, "{what}: a stated zero, inside the border");
        assert_eq!(pad.left, 9.0, "{what}: a stated side, inside the border");
        assert_eq!(
            pad.right, default.right,
            "{what}: an unstated side is iced's"
        );
        assert_eq!(
            pad.bottom, default.bottom,
            "{what}: an unstated side is iced's"
        );
    }
    Ok(())
}

/// Each widget's padding is its part's padding inside the border over that
/// widget's own iced default, on every preset; each widget's part leaves a
/// side unstated on some preset (ios-13's all four, the macOS presets' text
/// area), so its default is held.
#[cfg(feature = "widgets")]
#[test]
fn each_widgets_padding_is_its_parts_over_its_own_default() -> TestResult {
    use native_theme::{InputQuery, WidgetState};

    let input = InputQuery::from(WidgetState::NONE);
    let mut unstated = Vec::new();
    for (preset, r) in every_preset() {
        for (what, part) in [
            ("button", r.button.body(WidgetState::NONE)),
            ("input", r.input.field(input)),
            ("text area", r.text_area.field(input)),
            ("combo box", r.combo_box.field(WidgetState::NONE)),
        ] {
            for side in [
                native_theme::PartStated::PADDING_TOP,
                native_theme::PartStated::PADDING_RIGHT,
                native_theme::PartStated::PADDING_BOTTOM,
                native_theme::PartStated::PADDING_LEFT,
            ] {
                if !part.stated.contains(side) && !unstated.contains(&what) {
                    unstated.push(what);
                }
            }
        }
        assert_eq!(
            super::button_padding(&r)?,
            super::padding_inside(
                &r.button.body(WidgetState::NONE),
                iced_widget::button::DEFAULT_PADDING,
            ),
            "{preset:?} button"
        );
        assert_eq!(
            super::input_padding(&r)?,
            super::padding_inside(
                &r.input.field(input),
                iced_widget::text_input::DEFAULT_PADDING,
            ),
            "{preset:?} input"
        );
        assert_eq!(
            super::text_area_padding(&r)?,
            super::padding_inside(
                &r.text_area.field(input),
                iced_core::Padding::new(crate::TEXT_EDITOR_PADDING),
            ),
            "{preset:?} text area"
        );
        assert_eq!(
            super::combo_box_padding_with(&r, None)?,
            super::padding_inside(
                &r.combo_box.field(WidgetState::NONE),
                iced_widget::button::DEFAULT_PADDING,
            ),
            "{preset:?} combo box"
        );
    }
    unstated.sort_unstable();
    assert_eq!(
        unstated,
        ["button", "combo box", "input", "text area"],
        "each widget's own default is held on a side some preset leaves unstated"
    );
    Ok(())
}

/// The dialog's and the toolbar's padding are the stated sides: adwaita's
/// dialog 32 at the top and 24 elsewhere, as its header and footer end it,
/// inside its stroke, and
/// windows-11's toolbar bar 0 at the top, right and bottom and 4 at the
/// left, with no line width; the caller's default on a side the theme
/// leaves unstated.
#[test]
fn the_dialog_and_toolbar_paddings_are_the_stated_sides() -> TestResult {
    use native_theme::{PartStated, WidgetState};

    let default = iced_core::Padding::new(7.0);
    let r = Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    let line = super::line_width(&r.dialog.panel);
    let padding = super::dialog_padding(&r, default)?;
    assert_eq!(
        (padding.top, padding.right, padding.bottom, padding.left),
        (32.0 + line, 24.0 + line, 24.0 + line, 24.0 + line)
    );
    let mut panel = r.dialog.panel.clone();
    panel.stated = panel.stated.difference(PartStated::PADDING_TOP);
    assert_eq!(super::padding_inside(&panel, default).top, 7.0);

    let r = Theme::preset(Preset::Windows11).resolve(&ThemeContext::light());
    let padding = super::toolbar_padding(&r, default);
    assert_eq!(
        (padding.top, padding.right, padding.bottom, padding.left),
        (0.0, 0.0, 0.0, 4.0)
    );
    let mut bar = r.toolbar.bar(WidgetState::NONE);
    bar.stated = bar.stated.difference(PartStated::PADDING_LEFT);
    assert_eq!(super::padding_with(&bar, 0.0, default).left, 7.0);
    Ok(())
}

/// kde-breeze's chevron is centred in its 20px column
/// (`combo_box.arrow_area_width`) at the right inner edge, which the
/// theme's right side (0) measures to: 5px either side of the 10px
/// chevron, so the right padding is the line, 1, and those 5.
#[cfg(feature = "widgets")]
#[test]
fn combo_box_padding_centres_the_chevron_in_its_column() -> TestResult {
    use native_theme::WidgetState;

    let r = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
    let field = r.combo_box.field(WidgetState::NONE);
    assert_eq!(field.padding.right, 0.0);
    assert_eq!(
        (r.combo_box.arrow_area_width, super::chevron_size(&r)),
        (Some(20.0), Some(10.0))
    );
    assert_eq!(r.combo_box.arrow_inset, Some(1.0));
    assert_eq!(super::combo_box_padding(&r)?.right, 1.0 + 5.0);
    // K250: the arrow's centre 12 from the widget's edge, the field 1
    // (its margin) inside it.
    let margin = field.margin.right;
    assert_eq!(margin + 1.0 + 5.0 + 10.0 / 2.0, 12.0);
    Ok(())
}

/// kde-breeze states a 28px minimum for the text input (kde.md U44) and a
/// 30px one for the combo box (U80), and a 13px body font (10 pt in whole pixels, as Qt rounds it) at a 1.36
/// line height: each control's line box fills the minimum inside its
/// padding, and the theme's own line box stands where it is taller.
#[cfg(feature = "widgets")]
#[test]
fn control_line_height_reaches_the_stated_minimum() -> TestResult {
    use native_theme::WidgetState;

    let r = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
    let multiplier = r.typography.line_height_multiplier;
    let line = |size: f32, min: f32, pad: iced_core::Padding| match super::control_line_height(
        &r, size, min, pad,
    ) {
        iced_core::text::LineHeight::Absolute(px) => px.0,
        iced_core::text::LineHeight::Relative(_) => f32::NAN,
    };
    let input_pad = super::input_padding(&r)?;
    let [_, input_min] = r.input.field(WidgetState::NONE).min_size;
    let [_, combo_min] = r.combo_box.field(WidgetState::NONE).min_size;
    for (what, size, min, stated, pad) in [
        (
            "input",
            r.input.text(WidgetState::NONE).size_px,
            input_min,
            28.0,
            input_pad,
        ),
        (
            "combo box",
            r.combo_box.label(WidgetState::NONE).size_px,
            combo_min,
            30.0,
            super::combo_box_padding(&r)?,
        ),
    ] {
        let min = min.ok_or(format!("kde-breeze states no {what} least height"))?;
        assert_eq!(min, stated, "{what}: kde-breeze's stated minimum");
        let height = line(size, min, pad) + pad.top + pad.bottom;
        let own = size * multiplier + pad.top + pad.bottom;
        assert_eq!(height, min.max(own), "{what}: {height} for {min}");
    }
    // The input is 6 + 1 top and bottom: the 28px minimum leaves 14, below
    // the theme's 13 x 1.36 = 17.68 line box, which stands; a 40px minimum
    // leaves 26, which the line box fills.
    let size = r.input.text(WidgetState::NONE).size_px;
    let own = size * multiplier;
    assert!(own > 14.0, "the input's own line box is {own}");
    let input_min = input_min.ok_or("kde-breeze states no input least height")?;
    assert_eq!(line(size, input_min, input_pad), own);
    assert_eq!(line(size, 40.0, input_pad), 26.0);
    // A minimum below the theme's own line box leaves that line box.
    let body = r.typography.body.size_px;
    assert_eq!(
        line(body, 0.0, input_pad),
        body * multiplier,
        "a minimum below the line box leaves it"
    );
    Ok(())
}

/// kde-breeze lays its texts at the lines it states, which no multiplier
/// changes (S §3.1; kde-more.md K173, K174, measured: Qt's text line):
/// five rows of a list's label in `list.row`'s padding stand at 24·k, each
/// 24 high, as Breeze's rows in a framed list's viewport (0, 24, 48, 72,
/// 96); a body text of three lines is 54 high, the first title's line 25
/// and the monospace line 16.
#[cfg(feature = "widgets")]
#[test]
fn kde_texts_stand_on_their_stated_lines() -> TestResult {
    use iced_core::Padding;
    use iced_core::text::LineHeight;
    use iced_widget::{column, container, text};
    use native_theme::WidgetState;

    use crate::widgets::{El, Window};

    let r = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
    let absolute = |line: LineHeight| match line {
        LineHeight::Absolute(px) => px.0,
        LineHeight::Relative(_) => f32::NAN,
    };
    let label = r.list.item_label(WidgetState::NONE);
    let [top, right, bottom, left] = super::padding_of(&r.list.row(WidgetState::NONE));
    let pad = Padding {
        top: top.ok_or("no top padding")?,
        right: right.ok_or("no right padding")?,
        bottom: bottom.ok_or("no bottom padding")?,
        left: left.ok_or("no left padding")?,
    };
    let line = super::text_line_height(&r, &label, 0.0, pad);
    let rows: Vec<El<'_>> = (0..5)
        .map(|k| {
            container(
                text(format!("Row {k}"))
                    .size(label.size_px)
                    .line_height(line),
            )
            .padding(pad)
            .into()
        })
        .collect();
    let window = Window::new(column(rows).into(), iced_core::Size::new(200.0, 400.0))?;
    let tops: Vec<(f32, f32)> = iced_core::Layout::new(&window.node)
        .children()
        .map(|row| (row.bounds().y, row.bounds().height))
        .collect();
    assert_eq!(
        tops,
        (0..5_u8)
            .map(|k| (24.0 * f32::from(k), 24.0))
            .collect::<Vec<_>>()
    );

    let body = &r.typography.body;
    let three = text("one\ntwo\nthree")
        .size(body.size_px)
        .line_height(super::text_line_height(&r, body, 0.0, Padding::ZERO));
    let window = Window::new(three.into(), iced_core::Size::new(200.0, 400.0))?;
    assert_eq!(window.node.bounds().height, 54.0, "three body lines");

    let title = r.typography.title1.as_ref().ok_or("no first title")?;
    let lines = [
        (title, 25.0, "the first title"),
        (&r.typography.monospace, 16.0, "the monospace font"),
    ];
    for (style, want, what) in lines {
        assert_eq!(
            absolute(super::text_line_height(&r, style, 0.0, Padding::ZERO)),
            want,
            "{what}"
        );
    }
    Ok(())
}

/// kde-breeze's button is 82 wide outer at the least, with no least height
/// (issue #4's `Z1`), 6 + 1 on every side: its content is 68 wide at the
/// least, and has no least height.
#[cfg(feature = "widgets")]
#[test]
fn button_content_min_size_is_the_minimum_inside_the_padding() -> TestResult {
    use native_theme::WidgetState;

    let r = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
    let p = super::button_padding(&r)?;
    let [width, height] = r.button.body(WidgetState::NONE).min_size;
    let [min_width, min_height] = super::button_content_min_size(&r)?;
    assert_eq!(
        (width, height),
        (
            min_width.map(|w| w + p.left + p.right),
            min_height.map(|h| h + p.top + p.bottom)
        )
    );
    assert_eq!((min_width, min_height), (Some(68.0), None));
    let patch = ThemePatch::new().button(
        native_theme::ButtonRule::new()
            .body(native_theme::PartPatch::new().min_size([Some(0.0), Some(0.0)])),
    );
    let small = Theme::preset(Preset::KdeBreeze)
        .with_patch(patch)
        .resolve(&ThemeContext::light());
    assert_eq!(
        super::button_content_min_size(&small)?,
        [Some(0.0), Some(0.0)],
        "never below zero"
    );
    Ok(())
}

/// docs/platform-facts.md §2.21: qqc2-desktop-style's handle is the 18 of
/// the indicator on a 12-tall track, so `switch` overhangs the track by 3
/// above and below with it and seats it flush with the track's ends; laid
/// out headlessly (iced's null renderer, `()`).
#[cfg(feature = "widgets")]
#[test]
fn a_thumb_taller_than_its_track_sits_flush_with_its_ends() -> TestResult {
    use iced_core::widget::Tree;
    let r = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
    let s = super::switch_look(&r);
    assert!(
        s.thumb_diameter > s.track_height,
        "kde-breeze's thumb no longer overhangs its track"
    );
    for checked in [false, true] {
        let mut element: iced_core::Element<'_, (), iced_core::Theme, ()> =
            super::switch(&r, checked, Some(()))?;
        let mut tree = Tree::new(&element);
        let limits = iced_core::layout::Limits::new(
            iced_core::Size::ZERO,
            iced_core::Size::new(1000.0, 1000.0),
        );
        let node = element.as_widget_mut().layout(&mut tree, &(), &limits);
        let bounds = iced_core::Layout::new(&node).bounds();
        assert_eq!(
            (bounds.width, bounds.height),
            (s.track_width, s.thumb_diameter),
            "checked {checked}: the switch is the track's width and the thumb's height"
        );
        let (track, thumb) = crate::switch_parts(bounds, s.track_height, s.thumb_diameter, checked);
        assert_eq!(track.height, s.track_height);
        assert_eq!(
            thumb.y - track.y,
            (s.track_height - s.thumb_diameter) / 2.0,
            "checked {checked}: overhangs above and below alike"
        );
        if checked {
            assert_eq!(
                thumb.x + thumb.width,
                track.x + track.width,
                "on: flush right"
            );
        } else {
            assert_eq!(thumb.x, track.x, "off: flush left");
        }
    }
    Ok(())
}

/// The whole switch takes the pointer, the thumb's overhang included:
/// under kde-breeze the 18 thumb stands 3 above and below the 12 track
/// (docs/platform-facts.md §2.21), and a press there toggles it, as a
/// press on qqc2-desktop-style's indicator does; driven headlessly
/// (`iced_test`'s simulator).
#[cfg(feature = "widgets")]
#[test]
fn a_press_on_the_thumbs_overhang_toggles_the_switch() -> TestResult {
    let r = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
    let s = super::switch_look(&r);
    let overhang = (s.thumb_diameter - s.track_height) / 2.0;
    assert!(
        overhang > 0.0,
        "kde-breeze's thumb no longer overhangs its track"
    );
    for checked in [false, true] {
        let element: iced_core::Element<'_, bool, iced_core::Theme, iced::Renderer> =
            super::switch(&r, checked, Some(!checked))?;
        let mut ui = iced_test::Simulator::with_size(
            iced_core::Settings::default(),
            iced_core::Size::new(200.0, 100.0),
            element,
        );
        // Above the track, inside the thumb: its centre column, half the
        // overhang down from its top.
        let x = if checked {
            s.track_width - s.thumb_diameter / 2.0
        } else {
            s.thumb_diameter / 2.0
        };
        ui.point_at(iced_core::Point::new(x, overhang / 2.0));
        let _ = ui.simulate(iced_test::simulator::click());
        let sent: Vec<bool> = ui.into_messages().collect();
        assert_eq!(
            sent,
            [!checked],
            "checked {checked}: a press on the overhang"
        );
    }
    Ok(())
}

/// The active tab's line along the top takes its corners from
/// `tab.indicator(SELECTED).corners` alone (kde-breeze the selected tab's
/// two upper ones, K249), square where the indicator states none, also
/// where the selected tab states rounded ones (native_theme's `TabWidget`).
#[cfg(feature = "widgets")]
#[test]
fn the_tab_indicators_corners_are_its_own() -> TestResult {
    use native_theme::{PartStated, TabIndicatorSide, WidgetState};

    let r = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
    let indicator = r.tab.indicator(WidgetState::SELECTED);
    assert!(indicator.stated.contains(PartStated::CORNERS));
    let look = super::tab_indicator_look(&r, true)?.ok_or("kde-breeze's line")?;
    let own = crate::tab_indicator::top_corners(super::borders::part_radii(
        &indicator,
        "tab.indicator(SELECTED).corners",
    )?);
    assert_eq!(look.radius, own, "kde-breeze's own corners");
    let rounded = ThemePatch::new().tab(
        native_theme::TabRule::new()
            .states(WidgetState::SELECTED)
            .tab(native_theme::PartPatch::new().corners(native_theme::Corners::uniform(5.0))),
    );
    let mut seen = 0;
    for (preset, mut r) in every_preset_with(&rounded) {
        r.tab.indicator_side = Some(TabIndicatorSide::Top);
        let indicator = r.tab.indicator(WidgetState::SELECTED);
        let tab = r.tab.tab(WidgetState::SELECTED);
        assert!(tab.stated.contains(PartStated::CORNERS), "{preset:?}");
        if indicator.stated.contains(PartStated::CORNERS) {
            continue;
        }
        if let Some(look) = super::tab_indicator_look(&r, true)? {
            seen += 1;
            assert_eq!(
                look.radius,
                iced_core::border::Radius::default(),
                "{preset:?}: square, not the tab's"
            );
        }
    }
    assert!(
        seen > 0,
        "no preset with a rounded tab and an indicator without corners"
    );
    Ok(())
}

/// The active tab's line exists exactly where the theme states its fill,
/// thickness and side (docs/platform-facts.md §2.11): Breeze, GNOME and
/// Material draw one, Windows none; a thickness that is not a positive,
/// finite length draws none.
#[cfg(feature = "widgets")]
#[test]
fn a_tab_indicator_line_exists_where_the_theme_states_one() -> TestResult {
    use native_theme::{PartPatch, TabRule, WidgetState};

    type Line = Option<iced_core::Element<'static, (), iced_core::Theme, iced::Renderer>>;
    for (preset, drawn) in [
        (Preset::KdeBreeze, true),
        (Preset::Adwaita, true),
        (Preset::Material3, true),
        (Preset::Windows11, false),
    ] {
        let r = Theme::preset(preset).resolve(&ThemeContext::light());
        let line: Line = super::tab_indicator_line(&r)?;
        assert_eq!(line.is_some(), drawn, "{preset:?}");
    }
    for thickness in [0.0, -1.0] {
        let patch = ThemePatch::new().tab(
            TabRule::new()
                .states(WidgetState::SELECTED)
                .indicator(PartPatch::new().min_size([None, Some(thickness)])),
        );
        let r = Theme::preset(Preset::KdeBreeze)
            .with_patch(patch)
            .resolve(&ThemeContext::light());
        let [_, stated] = r.tab.indicator(WidgetState::SELECTED).min_size;
        assert_eq!(stated, Some(thickness), "the patch states {thickness}");
        let line: Line = super::tab_indicator_line(&r)?;
        assert!(line.is_none(), "a thickness of {thickness}");
    }
    Ok(())
}
