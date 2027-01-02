use super::*;

use crate::geometry::Edges;
use crate::geometry::{
    ComplexStroke, CornerCurve, CornerRadius, Corners, ShadowLayer, Stroke, StrokeAlign,
    StrokeSide, Transform,
};
use crate::layout::{
    ContextMenuDismissal, DialogButtonAlign, DialogButtonRole, DialogDefaultButton,
    DialogPlacement, LabelSide, MenuCheckStyle, OverlayDialogPlacement, PopupPlacement, TitleAlign,
};
use crate::marks::MarkShape;
use crate::motion::{Timing, TooltipCharTime, Transition};
use crate::paint::{BlendMode, ComplexPaint, GradientStop, MaterialKind, Paint, PaintLayer};
use crate::patch::{ButtonRule, IconPatch, PartPatch, SwitchPatch, TextPatch, WidgetPatchMap};
use crate::query::{
    ButtonShape, ButtonVariant, Scheme, StatusQuery, StyleQuery, ThemeContext, WidgetState,
};
use crate::roles::StatusKind;
use crate::style::{
    DecorationKind, FadeDrawn, FlagFade, FocusIndicator, FocusKind, FontWidth, IconRenderingMode,
    IconStated, PartClip, PartStated, TextDecoration,
};
use crate::widgets::{
    BevelFrame, ColorSwatch, MenuSection, ProgressStripes, SpinnerKind, StepButtons,
};

mod new_parts;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const RED: Color = Color::rgb(1.0, 0.0, 0.0);
const GREEN: Color = Color::rgb(0.0, 1.0, 0.0);
const BLUE: Color = Color::rgb(0.0, 0.0, 1.0);

/// Spec §7's example file, as the spec writes it.
#[cfg(feature = "palettes")]
const SPEC_EXAMPLE: &str = r##"
name = "Neon Glass"
base = "auto"                    # "auto" (Preset::detect(), zero OS I/O) or any Preset::as_str()
accent = "#7b2ff7"               # optional; #rgb, #rgba, #rrggbb, #rrggbbaa, srgb(...), or p3(...)
palette = "catppuccin-mocha"     # optional; bundled name OR inline `[palette]` table (mutually exclusive with `[palettes]`)
# Or dual-scheme:
# [palettes]
# light = "catppuccin-latte"
# dark = "catppuccin-mocha"

[metrics]                        # optional scaling overrides
corner_scale = 1.25
spacing_scale = 1.0

[typography]                     # optional font family overrides
font_family = "Inter"

[colors.window]                  # optional concrete overrides on any ColorRoles field
background = "#0b0d14"

[[widgets.button.rules]]
variant = "primary"
shape = "pill"
states = ["hover"]               # optional `not_states`, `size`, `surface`, `position`, `orientation`
body.fill = { kind = "linear_gradient", angle_deg = 135.0, stops = [{ offset = 0.0, color = "#7b2ff7" }, { offset = 1.0, color = "#00e5ff" }] }
body.shadows = [{ offset_y = 4.0, blur = 18.0, color = "#7b2ff780" }]
body.transform = { scale = [1.03, 1.03] }

[custom_colors]                  # optional app-specific tokens
editor_gutter = "#1a1e2e"
"##;

/// The body patch of the one button rule `lines` state.
fn body(lines: &str) -> Result<PartPatch, Box<dyn std::error::Error>> {
    let patch = ThemePatch::from_toml(&format!("[[widgets.button.rules]]\n{lines}\n"))?;
    let rule = patch.widget_rules.button.rules.first().ok_or("no rule")?;
    Ok(rule.body.clone())
}

/// The path of the `InvalidTheme` error `result` holds.
fn invalid<T: std::fmt::Debug>(result: Result<T, Error>) -> Result<String, String> {
    match result {
        Err(Error::InvalidTheme { path, .. }) => Ok(path),
        other => Err(format!("not InvalidTheme: {other:?}")),
    }
}

fn complex(layers: Vec<PaintLayer>) -> Paint {
    Paint::Complex(Arc::new(ComplexPaint {
        layers: Arc::from(layers),
    }))
}

fn sample_palette() -> Palette {
    Palette {
        name: Arc::from("Sample"),
        scheme: Scheme::Dark,
        window_bg: Color::from_srgb8(0x10, 0x11, 0x12, 0xff),
        view_bg: Color::from_srgb8(0x13, 0x14, 0x15, 0xff),
        surface_bg: Color::from_srgb8(0x16, 0x17, 0x18, 0xff),
        header_bg: Color::from_srgb8(0x19, 0x1a, 0x1b, 0xff),
        sidebar_bg: Color::from_srgb8(0x1c, 0x1d, 0x1e, 0xff),
        tooltip_bg: Color::from_srgb8(0x1f, 0x20, 0x21, 0xff),
        foreground: Color::WHITE,
        foreground_muted: Color::WHITE.with_alpha(0.6),
        border: RED,
        divider: GREEN,
        accent: BLUE,
        accent_fg: Color::WHITE,
        selection_bg: BLUE.with_alpha(0.3),
        selection_fg: Color::WHITE,
        link: BLUE,
        caret: Color::WHITE,
        error: RED,
        warning: Color::rgb(1.0, 1.0, 0.0),
        success: GREEN,
        info: Color::rgb(0.25, 0.5, 0.75),
    }
}

/// A patch that states something of every form a file spells.
fn sample_patch() -> ThemePatch {
    let gradient = complex(vec![
        PaintLayer::RadialGradient {
            center: [0.5, 0.25],
            radius: 0.75,
            stops: Arc::from([
                GradientStop {
                    offset: 0.0,
                    color: RED,
                },
                GradientStop {
                    offset: 1.0,
                    color: BLUE,
                },
            ]),
            blend: BlendMode::Multiply,
        },
        PaintLayer::Solid {
            color: GREEN,
            blend: BlendMode::Normal,
        },
    ]);
    let focus = FocusIndicator::new(
        FocusKind::Ring,
        Stroke::Uniform {
            width: 2.0,
            color: BLUE,
            align: StrokeAlign::Outside,
        },
        Stroke::None,
        1.0,
        None,
        None,
    );
    ThemePatch::new()
        .corner_scale(1.5)
        .spacing_scale(0.75)
        .font_family("Inter")
        .monospace_family("Fira Code")
        .custom_color("gutter", GREEN)
        .custom_metric("rail", 3.0)
        .button(
            ButtonRule::new()
                .variant(ButtonVariant::Primary)
                .shape(ButtonShape::Pill)
                .states(WidgetState::HOVER)
                .not_states(WidgetState::DISABLED)
                .body(
                    PartPatch::new()
                        .fill(gradient)
                        .stroke(Stroke::Uniform {
                            width: 1.0,
                            color: RED,
                            align: StrokeAlign::Inside,
                        })
                        .corners(Corners {
                            radius: CornerRadius::Uniform(6.0),
                            curve: CornerCurve::Continuous,
                        })
                        .shadows(None)
                        .opacity(0.5)
                        .min_size([None, Some(28.0)])
                        .focus(Some(Arc::new(focus))),
                )
                .label(
                    TextPatch::new()
                        .color(BLUE)
                        .optical_size(None)
                        .width(FontWidth::new(3)),
                )
                .icon(IconPatch::new().size(16.0).stroke_width(None)),
        )
}

// The example names bundled palettes.
#[cfg(feature = "palettes")]
#[test]
fn spec_example_reads() -> TestResult {
    let theme = Theme::from_toml(SPEC_EXAMPLE)?;
    let resolved = theme.resolve_current();
    assert_eq!(&*resolved.name, "Neon Glass");
    assert_eq!(resolved.preset, Preset::detect());
    // `catppuccin-mocha` is a dark palette, which locks the scheme.
    assert_eq!(resolved.context.scheme, Scheme::Dark);
    assert_eq!(
        resolved.colors.window.background,
        Some(Color::from_hex("#0b0d14")?)
    );
    assert_eq!(
        resolved.custom_colors.get("editor_gutter"),
        Some(&Color::from_hex("#1a1e2e")?)
    );
    let body = resolved.button.body(
        crate::query::ButtonQuery::primary()
            .pill()
            .state(WidgetState::HOVER),
    );
    assert_eq!(
        body.fill,
        complex(vec![PaintLayer::LinearGradient {
            angle_deg: 135.0,
            stops: Arc::from([
                GradientStop {
                    offset: 0.0,
                    color: Color::from_hex("#7b2ff7")?
                },
                GradientStop {
                    offset: 1.0,
                    color: Color::from_hex("#00e5ff")?
                },
            ]),
            blend: BlendMode::Normal,
        }])
    );
    assert_eq!(body.transform.scale, [1.03, 1.03]);
    Ok(())
}

#[cfg(feature = "palettes")]
#[test]
fn spec_example_dual_scheme_reads() -> TestResult {
    let text = SPEC_EXAMPLE
        .replace("palette = \"catppuccin-mocha\"", "")
        .replace("# [palettes]", "[palettes]")
        .replace("# light =", "light =")
        .replace("# dark =", "dark =");
    let theme = Theme::from_toml(&text)?;
    assert_eq!(&*theme.resolve_current().name, "Neon Glass");
    // Each context takes its own scheme's palette, and with it the palette's
    // scheme; the file's `[colors.window]` stands in both.
    let background = Some(Color::from_hex("#0b0d14")?);
    for (ctx, scheme) in [
        (ThemeContext::light(), Scheme::Light),
        (ThemeContext::dark(), Scheme::Dark),
    ] {
        let resolved = theme.resolve(&ctx);
        assert_eq!(resolved.context.scheme, scheme);
        assert_eq!(resolved.colors.window.background, background);
    }
    Ok(())
}

#[test]
fn paint_shorthands() -> TestResult {
    assert_eq!(body("body.fill = \"none\"")?.fill, Some(Paint::None));
    assert_eq!(
        body("body.fill = \"#ff0000\"")?.fill,
        Some(Paint::Solid(RED))
    );
    assert_eq!(
        body("body.fill = { kind = \"solid\", color = \"#00ff00\" }")?.fill,
        Some(complex(vec![PaintLayer::Solid {
            color: GREEN,
            blend: BlendMode::Normal
        }]))
    );
    assert_eq!(
        body("body.fill = [{ kind = \"solid\", color = \"#00ff00\", blend = \"screen\" }, { kind = \"radial_gradient\", center = [0.5, 0.5], radius = 1, stops = [] }]")?.fill,
        Some(complex(vec![
            PaintLayer::Solid { color: GREEN, blend: BlendMode::Screen },
            PaintLayer::RadialGradient {
                center: [0.5, 0.5],
                radius: 1.0,
                stops: Arc::from([]),
                blend: BlendMode::Normal,
            },
        ]))
    );
    let material = body(
        "body.fill = { kind = \"material\", material = \"acrylic\", blur_radius = 30.0, tint = \"#0000ff\", saturation = 1.25, luminosity_opacity = 0.5, noise_opacity = 0.25, fallback = \"#ff0000\" }",
    )?
    .fill
    .ok_or("no fill")?;
    let Paint::Complex(complex) = material else {
        return Err("not a layered paint".into());
    };
    let [PaintLayer::Material(spec)] = &*complex.layers else {
        return Err("not one material layer".into());
    };
    assert_eq!(spec.kind, MaterialKind::Acrylic);
    assert_eq!(spec.fallback, RED);
    Ok(())
}

#[test]
fn stroke_shorthands() -> TestResult {
    assert_eq!(body("body.stroke = \"none\"")?.stroke, Some(Stroke::None));
    assert_eq!(
        body("body.stroke = { width = 1, color = \"#ff0000\" }")?.stroke,
        Some(Stroke::Uniform {
            width: 1.0,
            color: RED,
            align: StrokeAlign::Inside
        })
    );
    assert_eq!(
        body("body.stroke = { width = 2.0, color = \"#ff0000\", align = \"center\" }")?.stroke,
        Some(Stroke::Uniform {
            width: 2.0,
            color: RED,
            align: StrokeAlign::Center
        })
    );
    let side = |width: f32, paint: Paint| StrokeSide { width, paint };
    assert_eq!(
        body(
            "body.stroke = { top = { width = 1.0, paint = \"#ff0000\" }, right = { width = 0.0, paint = \"none\" }, bottom = { width = 2.0, paint = \"#00ff00\" }, left = { width = 0.0, paint = \"none\" }, align = \"outside\" }"
        )?
        .stroke,
        Some(Stroke::Complex(Arc::new(ComplexStroke {
            top: side(1.0, Paint::Solid(RED)),
            right: side(0.0, Paint::None),
            bottom: side(2.0, Paint::Solid(GREEN)),
            left: side(0.0, Paint::None),
            align: StrokeAlign::Outside,
        })))
    );
    assert!(body("body.stroke = { width = 1.0 }").is_err());
    assert!(body("body.stroke = \"thin\"").is_err());
    Ok(())
}

#[test]
fn corners_shorthands() -> TestResult {
    let circular = |radius| Corners {
        radius,
        curve: CornerCurve::Circular,
    };
    assert_eq!(
        body("body.corners = \"none\"")?.corners,
        Some(circular(CornerRadius::None))
    );
    assert_eq!(
        body("body.corners = \"pill\"")?.corners,
        Some(circular(CornerRadius::Pill))
    );
    assert_eq!(
        body("body.corners = 4")?.corners,
        Some(circular(CornerRadius::Uniform(4.0)))
    );
    assert_eq!(
        body("body.corners = 4.5")?.corners,
        Some(circular(CornerRadius::Uniform(4.5)))
    );
    assert_eq!(
        body("body.corners = { radius = 8.0, curve = \"continuous\" }")?.corners,
        Some(Corners {
            radius: CornerRadius::Uniform(8.0),
            curve: CornerCurve::Continuous
        })
    );
    assert_eq!(
        body("body.corners = { radius = { top_left = 1, top_right = 2, bottom_right = 3, bottom_left = 4 } }")?.corners,
        Some(circular(CornerRadius::PerCorner {
            top_left: 1.0,
            top_right: 2.0,
            bottom_right: 3.0,
            bottom_left: 4.0,
        }))
    );
    assert_eq!(
        body("body.corners = { radius = { inset = 2.0, min_radius = 4.0 } }")?.corners,
        Some(circular(CornerRadius::Concentric {
            inset: 2.0,
            min_radius: 4.0
        }))
    );
    assert!(body("body.corners = { radius = { top_left = 1 } }").is_err());
    Ok(())
}

#[test]
fn shadow_and_transform_defaults() -> TestResult {
    let patch = body("body.shadows = [{ blur = 3.0 }]\nbody.transform = { rotation_deg = 90.0 }")?;
    assert_eq!(
        patch.shadows,
        Some(Some(Arc::from([ShadowLayer {
            blur: 3.0,
            ..ShadowLayer::default()
        }])))
    );
    assert_eq!(
        patch.transform,
        Some(Transform {
            rotation_deg: 90.0,
            ..Transform::default()
        })
    );
    Ok(())
}

#[test]
fn none_spellings() -> TestResult {
    let patch =
        body("body.shadows = \"none\"\nbody.min_size = [10, \"none\"]\nbody.focus = \"none\"")?;
    assert_eq!(patch.shadows, Some(None));
    assert_eq!(patch.min_size, Some([Some(10.0), None]));
    assert_eq!(patch.focus, Some(None));
    Ok(())
}

/// `fades = "none"` and `fades = []` read as stated with no fade, apply over kde-breeze, where the
/// part is then drawn by its fades with nothing covered, and round-trip.
#[test]
fn stated_no_fades_read_apply_and_round_trip() -> TestResult {
    let base = Theme::preset(Preset::KdeBreeze).resolve_current();
    let rest = crate::query::ButtonQuery::new(WidgetState::NONE);
    assert!(
        base.button
            .body(rest)
            .stated_fades()
            .is_some_and(|f| !f.is_empty())
    );
    for (value, read) in [("\"none\"", None), ("[]", Some(Arc::from([])))] {
        let line = format!("body.fades = {value}");
        assert_eq!(body(&line)?.fades, Some(read.clone()), "{value}");
        let file =
            format!("name = \"x\"\nbase = \"kde-breeze\"\n[[widgets.button.rules]]\n{line}\n");
        let resolved = Theme::from_toml(&file)?.resolve_current();
        let part = resolved.button.body(rest);
        assert_eq!(part.fades, read, "{value}");
        assert_eq!(part.stated_fades(), Some(&[][..]), "{value}");
        let patch = ThemePatch::from_toml(&format!("[[widgets.button.rules]]\n{line}\n"))?;
        let text = toml::to_string(&patch)?;
        assert_eq!(ThemePatch::from_toml(&text)?, patch, "{text}");
        let json = serde_json::to_string(&patch)?;
        assert_eq!(serde_json::from_str::<ThemePatch>(&json)?, patch, "{json}");
    }
    Ok(())
}

/// `stroke_inset` reads, applies over kde-breeze at the part's base and in a state's rule,
/// round-trips, and is refused where it is not finite or below 0.
#[test]
fn a_stroke_inset_reads_applies_and_round_trips() -> TestResult {
    let rest = crate::query::ButtonQuery::new(WidgetState::NONE);
    let hover = crate::query::ButtonQuery::new(WidgetState::HOVER);
    assert_eq!(body("body.stroke_inset = 0.25")?.stroke_inset, Some(0.25));
    let file = "name = \"x\"\nbase = \"kde-breeze\"\n[[widgets.button.rules]]\n\
                body.stroke_inset = 0.25\n[[widgets.button.rules]]\nstates = [\"hover\"]\n\
                body.stroke_inset = 0.75\n";
    let resolved = Theme::from_toml(file)?.resolve_current();
    assert_eq!(resolved.button.body(rest).stroke_inset, Some(0.25));
    assert_eq!(resolved.button.body(hover).stroke_inset, Some(0.75));
    let patch = ThemePatch::from_toml("[[widgets.button.rules]]\nbody.stroke_inset = 0.25\n")?;
    let text = toml::to_string(&patch)?;
    assert_eq!(ThemePatch::from_toml(&text)?, patch, "{text}");
    for value in ["-0.5", "nan", "inf"] {
        let patch = ThemePatch::from_toml(&format!(
            "[[widgets.button.rules]]\nbody.stroke_inset = {value}\n"
        ));
        assert_eq!(
            invalid(patch),
            Ok("widgets.button.rules[0].body.stroke_inset".to_owned()),
            "{value}"
        );
    }
    Ok(())
}

/// `clip` reads, applies over a preset that states none at the part's base, and round-trips.
#[test]
fn a_part_s_clip_reads_applies_and_round_trips() -> TestResult {
    let rest = crate::query::ButtonQuery::new(WidgetState::NONE);
    assert_eq!(
        body("body.clip = \"device_pixel_box\"")?.clip,
        Some(PartClip::DevicePixelBox)
    );
    let file = "name = \"x\"\nbase = \"adwaita\"\n[[widgets.button.rules]]\n\
                body.clip = \"device_pixel_box\"\n";
    let resolved = Theme::from_toml(file)?.resolve_current();
    assert_eq!(
        resolved.button.body(rest).clip,
        Some(PartClip::DevicePixelBox)
    );
    let base = Theme::preset(Preset::Adwaita).resolve_current();
    assert_eq!(base.button.body(rest).clip, None);
    let patch =
        ThemePatch::from_toml("[[widgets.button.rules]]\nbody.clip = \"device_pixel_box\"\n")?;
    let text = toml::to_string(&patch)?;
    assert_eq!(ThemePatch::from_toml(&text)?, patch, "{text}");
    Ok(())
}

/// A fade that names a property no reader can mix between two looks is refused at its
/// `properties`; one of fill, stroke, corners, shadows, opacity, transform, padding and margin is
/// read.
#[test]
fn a_fade_of_a_property_no_reader_mixes_is_refused() -> TestResult {
    let fade = |property: &str| {
        format!(
            "[[widgets.checkbox.rules]]\nindicator.fades = [{{ flags = [\"hover\"], unless = [], \
             properties = [\"{property}\"], drawn = \"both\", transition = {{ duration_ms = 100, \
             delay_ms = 0, timing = \"linear\" }} }}]"
        )
    };
    for property in [
        "cursor",
        "fades",
        "transition",
        "ripple",
        "min_size",
        "max_size",
        "stroke_inset",
        "clip",
    ] {
        assert_eq!(
            invalid(ThemePatch::from_toml(&fade(property)))?,
            "widgets.checkbox.rules[0].indicator.fades[0].properties",
            "{property}"
        );
    }
    for property in [
        "fill",
        "stroke",
        "corners",
        "shadows",
        "opacity",
        "transform",
        "padding_top",
        "margin_left",
        "focus",
    ] {
        ThemePatch::from_toml(&fade(property))?;
    }
    Ok(())
}

/// `Timing::Steps(0)` draws no curve: a theme file is refused for it in a part's transition, a
/// part's fade and an icon's fade, at the timing; one step is read.
#[test]
fn zero_steps_are_refused() -> TestResult {
    let timing = |steps: u16| {
        format!("{{ duration_ms = 100, delay_ms = 0, timing = {{ steps = {steps} }} }}")
    };
    let fade = |property: &str, steps| {
        format!(
            "[{{ flags = [\"hover\"], unless = [], properties = [\"{property}\"], drawn = \
             \"both\", transition = {} }}]",
            timing(steps)
        )
    };
    let cases = |steps| {
        [
            (
                format!("indicator.transition = {}", timing(steps)),
                "widgets.checkbox.rules[0].indicator.transition.timing",
            ),
            (
                format!("indicator.fades = {}", fade("fill", steps)),
                "widgets.checkbox.rules[0].indicator.fades[0].transition.timing",
            ),
            (
                format!("checkmark.fades = {}", fade("color", steps)),
                "widgets.checkbox.rules[0].checkmark.fades[0].transition.timing",
            ),
        ]
    };
    for (lines, path) in cases(0) {
        assert_eq!(
            invalid(ThemePatch::from_toml(&format!(
                "[[widgets.checkbox.rules]]\n{lines}\n"
            )))?,
            path
        );
    }
    for (lines, _) in cases(1) {
        ThemePatch::from_toml(&format!("[[widgets.checkbox.rules]]\n{lines}\n"))?;
    }
    Ok(())
}

/// Spec §2.5, C8: an icon's fade of a property no reader mixes is refused, its mixed properties
/// are read; a rule that requires a state may not state an icon's fades.
#[test]
fn an_icon_fade_is_checked_as_a_part_s() -> TestResult {
    let fade = |states: &str, property: &str| {
        format!(
            "[[widgets.checkbox.rules]]\nstates = [{states}]\ncheckmark.fades = [{{ flags = \
             [\"hover\"], unless = [], properties = [\"{property}\"], drawn = \"both\", \
             transition = {{ duration_ms = 100, delay_ms = 0, timing = \"linear\" }} }}]"
        )
    };
    for property in ["rendering_mode", "blend_mode", "weight", "fades"] {
        assert_eq!(
            invalid(ThemePatch::from_toml(&fade("", property)))?,
            "widgets.checkbox.rules[0].checkmark.fades[0].properties",
            "{property}"
        );
    }
    for property in ["size", "color", "opacity", "stroke_width"] {
        ThemePatch::from_toml(&fade("", property))?;
    }
    assert_eq!(
        invalid(ThemePatch::from_toml(&fade("\"hover\"", "color")))?,
        "widgets.checkbox.rules[0].checkmark.fades"
    );
    Ok(())
}

/// Spec §2.5, C8: a fade's `layered` and `restarts` are optional, read where given and written
/// only where true; an unknown key of a fade is still refused; an icon's fades round-trip.
#[test]
fn layered_and_restarts_are_read_and_written_only_where_true() -> TestResult {
    let fades = |extra: &str| {
        format!(
            "[[widgets.checkbox.rules]]\nindicator.fades = [{{ flags = [\"hover\"], unless = [], \
             properties = [\"fill\"], drawn = \"both\", transition = {{ duration_ms = 100, \
             delay_ms = 0, timing = \"linear\" }}{extra} }}]\ncheckmark.fades = [{{ flags = \
             [\"hover\"], unless = [\"disabled\"], properties = [\"color\"], drawn = \"both\", \
             transition = {{ duration_ms = 100, delay_ms = 0, timing = {{ steps = 10 }} }} }}]"
        )
    };
    let plain = ThemePatch::from_toml(&fades(""))?;
    let both = ThemePatch::from_toml(&fades(", layered = true, restarts = true"))?;
    let off = ThemePatch::from_toml(&fades(", layered = false, restarts = false"))?;
    assert_eq!(off, plain);
    assert_ne!(both, plain);
    let resolved = |extra: &str| -> Result<_, Error> {
        let theme = Theme::from_toml(&format!(
            "name = \"x\"\nbase = \"kde-breeze\"\n{}",
            fades(extra)
        ))?
        .resolve_current();
        Ok((
            theme.checkbox.indicator(WidgetState::NONE),
            theme.checkbox.checkmark(WidgetState::NONE),
        ))
    };
    let (indicator, checkmark) = resolved(", layered = true, restarts = true")?;
    let fade = indicator
        .stated_fades()
        .and_then(<[_]>::first)
        .ok_or("no fade")?;
    assert!(fade.layered && fade.restarts);
    let mark = checkmark
        .stated_fades()
        .and_then(<[_]>::first)
        .ok_or("no icon fade")?;
    assert_eq!(
        (mark.properties, mark.unless, mark.transition.timing),
        (IconStated::COLOR, WidgetState::DISABLED, Timing::Steps(10))
    );
    let (indicator, _) = resolved("")?;
    let fade = indicator
        .stated_fades()
        .and_then(<[_]>::first)
        .ok_or("no fade")?;
    assert!(!fade.layered && !fade.restarts);
    let written = toml::to_string(&plain)?;
    assert!(
        !written.contains("layered") && !written.contains("restarts"),
        "{written}"
    );
    assert_eq!(ThemePatch::from_toml(&written)?, plain, "{written}");
    let written = toml::to_string(&both)?;
    assert!(
        written.contains("layered = true") && written.contains("restarts = true"),
        "{written}"
    );
    assert_eq!(ThemePatch::from_toml(&written)?, both, "{written}");
    let json = serde_json::to_string(&both)?;
    assert_eq!(serde_json::from_str::<ThemePatch>(&json)?, both, "{json}");
    assert!(ThemePatch::from_toml(&fades(", stepped = true")).is_err());
    Ok(())
}

/// Core C9.1 (spec §2.6): `checked_fill_alpha` is read and written on the check box and the radio
/// button; a value outside 0 to 1 or not finite is refused, as an opacity is.
#[test]
fn a_checked_fill_alpha_is_read_written_and_checked() -> TestResult {
    for widget in ["checkbox", "radio"] {
        let file = format!("[widgets.{widget}]\nchecked_fill_alpha = 0.6\n");
        let patch = ThemePatch::from_toml(&file)?;
        let written = toml::to_string(&patch)?;
        assert!(written.contains("checked_fill_alpha = 0.6"), "{written}");
        assert_eq!(ThemePatch::from_toml(&written)?, patch, "{written}");
        let theme = Theme::from_toml(&format!("name = \"x\"\nbase = \"material-3\"\n{file}"))?
            .resolve(&ThemeContext::light());
        let alpha = match widget {
            "checkbox" => theme.checkbox.checked_fill_alpha,
            _ => theme.radio.checked_fill_alpha,
        };
        assert_eq!(alpha, Some(0.6), "{widget}");
        for value in ["1.5", "-0.1", "nan", "inf"] {
            assert_eq!(
                invalid(ThemePatch::from_toml(&format!(
                    "[widgets.{widget}]\nchecked_fill_alpha = {value}\n"
                )))?,
                format!("widgets.{widget}.checked_fill_alpha"),
                "{widget} {value}"
            );
        }
    }
    Ok(())
}

/// Core C10.3 (spec §2.6): `hover_line_over` is read, written and laid over its base on the check
/// box and the radio button; what is not a boolean is the reader's error.
#[test]
fn a_hover_line_over_is_read_written_and_checked() -> TestResult {
    for widget in ["checkbox", "radio"] {
        for stated in [true, false] {
            let file = format!("[widgets.{widget}]\nhover_line_over = {stated}\n");
            let patch = ThemePatch::from_toml(&file)?;
            let written = toml::to_string(&patch)?;
            assert!(
                written.contains(&format!("hover_line_over = {stated}")),
                "{written}"
            );
            assert_eq!(ThemePatch::from_toml(&written)?, patch, "{written}");
            for base in ["material-3", "kde-breeze"] {
                let theme = Theme::from_toml(&format!("name = \"x\"\nbase = \"{base}\"\n{file}"))?
                    .resolve(&ThemeContext::light());
                let over = match widget {
                    "checkbox" => theme.checkbox.hover_line_over,
                    _ => theme.radio.hover_line_over,
                };
                assert_eq!(over, Some(stated), "{widget} on {base}");
            }
        }
        for value in ["1", "\"true\"", "{}"] {
            let file = format!("[widgets.{widget}]\nhover_line_over = {value}\n");
            assert!(ThemePatch::from_toml(&file).is_err(), "{widget} {value}");
        }
    }
    Ok(())
}

/// The design ruling on the class (d) items, item 19: `indeterminate_ignores_motion` is read,
/// written and laid over its base on the progress bar; what is not a boolean is the reader's error.
#[test]
fn a_busy_bar_s_motion_is_read_written_and_checked() -> TestResult {
    for stated in [true, false] {
        let file = format!("[widgets.progress_bar]\nindeterminate_ignores_motion = {stated}\n");
        let patch = ThemePatch::from_toml(&file)?;
        let written = toml::to_string(&patch)?;
        assert!(
            written.contains(&format!("indeterminate_ignores_motion = {stated}")),
            "{written}"
        );
        assert_eq!(ThemePatch::from_toml(&written)?, patch, "{written}");
        for base in ["material-3", "kde-breeze"] {
            let theme = Theme::from_toml(&format!("name = \"x\"\nbase = \"{base}\"\n{file}"))?
                .resolve(&ThemeContext::light());
            assert_eq!(
                theme.progress_bar.indeterminate_ignores_motion,
                Some(stated),
                "{base}"
            );
        }
    }
    for value in ["1", "\"true\"", "{}"] {
        let file = format!("[widgets.progress_bar]\nindeterminate_ignores_motion = {value}\n");
        assert!(ThemePatch::from_toml(&file).is_err(), "{value}");
    }
    Ok(())
}

/// Probe Q9 (K532): `indeterminate_reversed` is read, written and laid over its base on the
/// progress bar; what is not a boolean is the reader's error.
#[test]
fn a_busy_bar_s_direction_is_read_written_and_checked() -> TestResult {
    for stated in [true, false] {
        let file = format!("[widgets.progress_bar]\nindeterminate_reversed = {stated}\n");
        let patch = ThemePatch::from_toml(&file)?;
        let written = toml::to_string(&patch)?;
        assert!(
            written.contains(&format!("indeterminate_reversed = {stated}")),
            "{written}"
        );
        assert_eq!(ThemePatch::from_toml(&written)?, patch, "{written}");
        for base in ["material-3", "kde-breeze"] {
            let theme = Theme::from_toml(&format!("name = \"x\"\nbase = \"{base}\"\n{file}"))?
                .resolve(&ThemeContext::light());
            assert_eq!(
                theme.progress_bar.indeterminate_reversed,
                Some(stated),
                "{base}"
            );
        }
    }
    for value in ["1", "\"true\"", "{}"] {
        let file = format!("[widgets.progress_bar]\nindeterminate_reversed = {value}\n");
        assert!(ThemePatch::from_toml(&file).is_err(), "{value}");
    }
    Ok(())
}

/// Core C9.5 (spec §2.6): `idle_line_weight` is read and written on the scroll bar; a value outside
/// 0 to 1 or not finite is refused, as an opacity is.
#[test]
fn an_idle_line_weight_is_read_written_and_checked() -> TestResult {
    let file = "[widgets.scrollbar]\nidle_line_weight = 0.6\n";
    let patch = ThemePatch::from_toml(file)?;
    let written = toml::to_string(&patch)?;
    assert!(written.contains("idle_line_weight = 0.6"), "{written}");
    assert_eq!(ThemePatch::from_toml(&written)?, patch, "{written}");
    let theme = Theme::from_toml(&format!("name = \"x\"\nbase = \"material-3\"\n{file}"))?
        .resolve(&ThemeContext::light());
    assert_eq!(theme.scrollbar.idle_line_weight, Some(0.6));
    for value in ["1.5", "-0.1", "nan", "inf"] {
        assert_eq!(
            invalid(ThemePatch::from_toml(&format!(
                "[widgets.scrollbar]\nidle_line_weight = {value}\n"
            )))?,
            "widgets.scrollbar.idle_line_weight",
            "{value}"
        );
    }
    Ok(())
}

/// Core C11 (spec §2.6): a colour combo box's swatch is read, written and laid over its base whole;
/// each of its numbers is checked, only the field inset may be negative, and a table without one of
/// the keys is refused, naming it.
#[test]
fn a_swatch_is_read_written_and_checked() -> TestResult {
    const KEYS: [(&str, &str); 7] = [
        (
            "field_inset",
            "{ top = 0.0, right = -1.0, bottom = 0.0, left = 0.0 }",
        ),
        ("row_inset", "3.0"),
        ("radius", "2.0"),
        (
            "highlight_margin",
            "{ top = 1.0, right = 2.0, bottom = 1.0, left = 2.0 }",
        ),
        ("text_inset", "1.0"),
        ("dark_text_above", "0.5"),
        ("max_rows", "13"),
    ];
    // the file with `key`'s value replaced, or without the key where there is none
    let file = |key: &str, value: Option<&str>| {
        let keys: Vec<String> = KEYS
            .iter()
            .filter_map(|&(name, usual)| {
                let value = if name == key { value? } else { usual };
                Some(format!("{name} = {value}"))
            })
            .collect();
        format!("[widgets.combo_box]\nswatch = {{ {} }}\n", keys.join(", "))
    };
    let text = file("max_rows", Some("12"));
    let patch = ThemePatch::from_toml(&text)?;
    let written = toml::to_string(&patch)?;
    assert_eq!(ThemePatch::from_toml(&written)?, patch, "{written}");
    let swatch = ColorSwatch::new(
        Edges::new(0.0, -1.0, 0.0, 0.0),
        3.0,
        2.0,
        Edges::new(1.0, 2.0, 1.0, 2.0),
        1.0,
        0.5,
        12,
    );
    for base in ["material-3", "kde-breeze"] {
        let theme = Theme::from_toml(&format!("name = \"x\"\nbase = \"{base}\"\n{text}"))?
            .resolve(&ThemeContext::light());
        assert_eq!(theme.combo_box.swatch, Some(swatch), "{base}");
    }
    for (key, value, path) in [
        (
            "field_inset",
            "{ top = 0.0, right = nan, bottom = 0.0, left = 0.0 }",
            "field_inset.right",
        ),
        ("row_inset", "-3.0", "row_inset"),
        ("radius", "inf", "radius"),
        (
            "highlight_margin",
            "{ top = 1.0, right = 2.0, bottom = -1.0, left = 2.0 }",
            "highlight_margin.bottom",
        ),
        (
            "highlight_margin",
            "{ top = nan, right = 2.0, bottom = 1.0, left = 2.0 }",
            "highlight_margin.top",
        ),
        ("text_inset", "-1.0", "text_inset"),
        ("text_inset", "nan", "text_inset"),
        ("dark_text_above", "1.5", "dark_text_above"),
        ("dark_text_above", "-0.1", "dark_text_above"),
        ("dark_text_above", "nan", "dark_text_above"),
        ("max_rows", "0", "max_rows"),
    ] {
        assert_eq!(
            invalid(ThemePatch::from_toml(&file(key, Some(value))))?,
            format!("widgets.combo_box.swatch.{path}"),
            "{key} = {value}"
        );
    }
    for (key, _) in KEYS {
        match ThemePatch::from_toml(&file(key, None)) {
            Ok(_) => return Err(format!("read without {key}").into()),
            Err(error) => assert!(
                error.to_string().contains(&format!("`{key}`")),
                "{key}: {error}"
            ),
        }
    }
    Ok(())
}

/// Spec §2.5, R13: a `Leaving` fade is drawn only as it goes off. A theme file gives the pressed
/// button its own line: on pointer enter the button's line fade is on, and its ends would mix the
/// hovered line with that pressed line, but it does not run, so the hovered line shows at once.
#[test]
fn a_leaving_fade_mixes_nothing_on_the_way_in() -> TestResult {
    let resolved = Theme::from_toml(
        "name = \"x\"\nbase = \"kde-breeze\"\n[[widgets.button.rules]]\nstates = [\"pressed\"]\n\
         body.stroke = { width = 1, color = \"#ff0000\" }\n",
    )?
    .resolve_current();
    let body = |state| resolved.button.body(crate::query::ButtonQuery::new(state));
    let fades = body(WidgetState::NONE)
        .stated_fades()
        .map(<[FlagFade]>::to_vec)
        .ok_or("no fades")?;
    let line = fades
        .iter()
        .find(|fade| fade.properties.contains(PartStated::STROKE))
        .ok_or("no line fade")?;
    assert_eq!(line.drawn, FadeDrawn::Leaving);
    let (a, b) = line.ends(WidgetState::HOVER);
    assert!(line.is_on(WidgetState::HOVER));
    assert_eq!(body(a).stroke, body(WidgetState::HOVER).stroke);
    assert_ne!(body(a).stroke, body(b).stroke);
    for progress in [0.0, 0.3, 0.9] {
        assert!(!line.runs(true, progress), "{progress}");
        assert!(line.runs(false, progress.max(0.1)), "{progress}");
    }
    Ok(())
}

#[test]
fn widget_tables() -> TestResult {
    let patch = ThemePatch::from_toml(
        "[widgets.spinner]\ncolor = \"#ffffff\"\n\n[widgets.tooltip]\npanel.fill = \"#202020\"\n\n[widgets.button]\nicon_text_gap = 6.0\n",
    )?;
    assert_eq!(patch.widget_rules.spinner.color, Some(Color::WHITE));
    assert_eq!(
        patch.widget_rules.tooltip.panel.fill,
        Some(Paint::Solid(Color::from_hex("#202020")?))
    );
    assert_eq!(patch.widget_rules.button.icon_text_gap, Some(6.0));
    Ok(())
}

#[test]
fn switch_label_placement_reads_and_round_trips() -> TestResult {
    let patch = ThemePatch::from_toml(
        "[widgets.switch]\nlabel_side = \"leading\"\nlabel_gap_stretches = true\n",
    )?;
    assert_eq!(
        patch.widget_rules.switch.label_side,
        Some(LabelSide::Leading)
    );
    assert_eq!(patch.widget_rules.switch.label_gap_stretches, Some(true));
    let expected = ThemePatch::new().widget_rules(
        WidgetPatchMap::new().switch(
            SwitchPatch::new()
                .label_side(LabelSide::Leading)
                .label_gap_stretches(true),
        ),
    );
    assert_eq!(patch, expected);
    let trailing = ThemePatch::new().widget_rules(
        WidgetPatchMap::new().switch(
            SwitchPatch::new()
                .label_side(LabelSide::Trailing)
                .label_gap_stretches(false),
        ),
    );
    for patch in [expected, trailing] {
        let text = toml::to_string(&patch)?;
        assert_eq!(ThemePatch::from_toml(&text)?, patch, "{text}");
    }
    Ok(())
}

#[test]
fn unknown_keys_are_invalid() -> TestResult {
    invalid(ThemePatch::from_toml("bogus = 1"))?;
    invalid(ThemePatch::from_toml("[metrics]\ncorner_radius = 1.0"))?;
    invalid(ThemePatch::from_toml("[[widgets.button.rules]]\nbogus = 1"))?;
    invalid(ThemePatch::from_toml(
        "[[widgets.button.rules]]\nbody.filll = \"none\"",
    ))?;
    invalid(ThemePatch::from_toml("[widgets.knob]\ncolor = \"#ffffff\""))?;
    invalid(ThemePatch::from_toml(
        "[[widgets.button.rules]]\nstates = [\"hovered\"]",
    ))?;
    // A theme file's own keys are not a patch's.
    invalid(ThemePatch::from_toml("name = \"x\""))?;
    invalid(Theme::from_toml(
        "name = \"x\"\nbase = \"adwaita\"\nbogus = 1",
    ))?;
    invalid(Palette::from_toml("name = \"x\""))?;
    let path = invalid(ThemePatch::from_toml("[metrics]\n  corner_radius = 1.0"))?;
    assert_eq!(path, "line 2, column 3");
    Ok(())
}

#[test]
fn selectors_on_static_widgets_are_invalid() -> TestResult {
    invalid(ThemePatch::from_toml(
        "[[widgets.tooltip.rules]]\nstates = [\"hover\"]\npanel.fill = \"#202020\"",
    ))?;
    invalid(ThemePatch::from_toml(
        "[widgets.dialog]\nstates = [\"hover\"]",
    ))?;
    invalid(ThemePatch::from_toml(
        "[widgets.popover]\nvariant = \"primary\"",
    ))?;
    Ok(())
}

#[test]
fn not_toml_is_a_toml_error() {
    assert!(matches!(
        ThemePatch::from_toml("[metrics"),
        Err(Error::Toml(_))
    ));
    assert!(matches!(Theme::from_toml("name = "), Err(Error::Toml(_))));
    assert!(matches!(Palette::from_toml("= 1"), Err(Error::Toml(_))));
    assert!(matches!(
        Palette::from_toml("= 1").map_err(|err| err.kind()),
        Err(crate::ErrorKind::Parse)
    ));
}

#[test]
fn unknown_names() {
    assert!(matches!(
        Theme::from_toml("name = \"x\"\nbase = \"beos\""),
        Err(Error::UnknownPreset { name }) if name == "beos"
    ));
    let unknown_palette = Theme::from_toml("name = \"x\"\nbase = \"adwaita\"\npalette = \"nope\"");
    if cfg!(feature = "palettes") {
        assert!(matches!(unknown_palette, Err(Error::UnknownPalette { name }) if name == "nope"));
    } else {
        assert!(matches!(
            unknown_palette,
            Err(Error::FeatureDisabled {
                feature: "palettes",
                ..
            })
        ));
    }
}

#[cfg(not(feature = "palettes"))]
#[test]
fn bundled_names_need_the_palettes_feature() {
    assert!(matches!(
        Theme::from_toml("name = \"x\"\nbase = \"adwaita\"\npalette = \"nord\""),
        Err(Error::FeatureDisabled {
            feature: "palettes",
            ..
        })
    ));
}

#[test]
fn palette_and_palettes_are_exclusive() -> TestResult {
    let path = invalid(Theme::from_toml(
        "name = \"x\"\nbase = \"adwaita\"\npalette = \"nord\"\n[palettes]\nlight = \"nord\"\ndark = \"nord\"",
    ))?;
    assert_eq!(path, "palettes");
    Ok(())
}

#[test]
fn values_failing_the_strict_check_are_invalid() -> TestResult {
    let theme =
        |section: &str| Theme::from_toml(&format!("name = \"x\"\nbase = \"adwaita\"\n{section}"));
    assert_eq!(
        invalid(ThemePatch::from_toml("[metrics]\ncorner_scale = nan"))?,
        "metrics.corner_scale"
    );
    assert_eq!(
        invalid(theme("[metrics]\nspacing_scale = inf"))?,
        "metrics.spacing_scale"
    );
    assert_eq!(
        invalid(theme("[metrics]\ncorner_scale = -1.0"))?,
        "metrics.corner_scale"
    );
    assert_eq!(
        invalid(ThemePatch::from_toml(
            "[[widgets.button.rules]]\nbody.corners = -2.0"
        ))?,
        "widgets.button.rules[0].body.corners.radius"
    );
    assert_eq!(
        invalid(ThemePatch::from_toml(
            "[[widgets.button.rules]]\nbody.stroke = { width = -1.0, color = \"#ff0000\" }"
        ))?,
        "widgets.button.rules[0].body.stroke.width"
    );
    assert_eq!(
        invalid(ThemePatch::from_toml(
            "[[widgets.button.rules]]\nbody.shadows = [{ blur = -4.0 }]"
        ))?,
        "widgets.button.rules[0].body.shadows[0].blur"
    );
    assert_eq!(
        invalid(ThemePatch::from_toml(
            "[[widgets.button.rules]]\nbody.opacity = 1.5"
        ))?,
        "widgets.button.rules[0].body.opacity"
    );
    assert_eq!(
        invalid(ThemePatch::from_toml(
            "[widgets.tooltip]\npanel.opacity = -0.5"
        ))?,
        "widgets.tooltip.panel.opacity"
    );
    assert_eq!(
        invalid(theme(
            "accent = \"srgb(1, 0, 0, 1)\"\n[custom_metrics]\nrail = nan"
        ))?,
        "custom_metrics.rail"
    );
    let mut palette = toml::to_string(&sample_palette())?;
    palette = palette.replace("caret = \"#ffffff\"", "caret = \"srgb(inf, 0, 0, 1)\"");
    invalid(Palette::from_toml(&palette))?;
    Ok(())
}

#[test]
fn inline_palettes() -> TestResult {
    let inline = toml::to_string(&sample_palette())?;
    let theme = Theme::from_toml(&format!(
        "name = \"x\"\nbase = \"adwaita\"\n[palette]\n{inline}"
    ))?;
    assert_eq!(theme.resolve_current().context.scheme, Scheme::Dark);
    let light_palette = Palette {
        name: Arc::from("Sample Light"),
        scheme: Scheme::Light,
        window_bg: Color::from_srgb8(0xf0, 0xf1, 0xf2, 0xff),
        ..sample_palette()
    };
    let light = toml::to_string(&light_palette)?;
    let pair = Theme::from_toml(&format!(
        "name = \"x\"\nbase = \"kde-breeze\"\n[palettes.light]\n{light}\n[palettes.dark]\n{inline}"
    ))?;
    // Each context resolves in its palette's scheme, with that palette's
    // window background.
    assert_ne!(light_palette.window_bg, sample_palette().window_bg);
    for (ctx, palette) in [
        (ThemeContext::light(), &light_palette),
        (ThemeContext::dark(), &sample_palette()),
    ] {
        let resolved = pair.resolve(&ctx);
        assert_eq!(resolved.context.scheme, palette.scheme);
        assert_eq!(resolved.colors.window.background, Some(palette.window_bg));
    }
    Ok(())
}

#[test]
fn theme_file_palettes_and_accent_are_checked() -> TestResult {
    let reason = |result: Result<Theme, Error>| match result {
        Err(Error::InvalidTheme { reason, .. }) => Ok(reason),
        other => Err(format!("not InvalidTheme: {other:?}")),
    };
    let missing = reason(Theme::from_toml(
        "name = \"x\"\nbase = \"kde-breeze\"\n[palettes]\nlight = \"nord\"",
    ))?;
    assert!(missing.contains("missing field `dark`"), "{missing}");
    let accent = reason(Theme::from_toml(
        "name = \"x\"\nbase = \"kde-breeze\"\naccent = \"not a colour\"",
    ))?;
    assert!(accent.contains("not a colour"), "{accent}");
    // A colour that is not finite does not parse.
    invalid(Theme::from_toml(
        "name = \"x\"\nbase = \"kde-breeze\"\naccent = \"srgb(inf, 0, 0, 1)\"",
    ))?;
    let inline = toml::to_string(&sample_palette())?
        .replace("caret = \"#ffffff\"", "caret = \"srgb(1, inf, 1, 1)\"");
    invalid(Theme::from_toml(&format!(
        "name = \"x\"\nbase = \"kde-breeze\"\n[palette]\n{inline}"
    )))?;
    let partial = reason(Theme::from_toml(
        "name = \"x\"\nbase = \"kde-breeze\"\n[palette]\nname = \"p\"\nscheme = \"dark\"",
    ))?;
    assert!(partial.contains("missing field"), "{partial}");
    Ok(())
}

#[test]
fn palette_round_trips() -> TestResult {
    let palette = sample_palette();
    let text = toml::to_string(&palette)?;
    assert_eq!(Palette::from_toml(&text)?, palette, "{text}");
    let json = serde_json::to_string(&palette)?;
    assert_eq!(serde_json::from_str::<Palette>(&json)?, palette, "{json}");
    for name in Palette::BUNDLED_NAMES {
        let bundled = Palette::from_name(name).ok_or("a bundled name without its palette")?;
        assert_eq!(
            Palette::from_toml(&toml::to_string(&bundled)?)?,
            bundled,
            "{name}"
        );
        assert_eq!(
            serde_json::from_str::<Palette>(&serde_json::to_string(&bundled)?)?,
            bundled
        );
    }
    Ok(())
}

#[test]
fn patch_round_trips() -> TestResult {
    let patch = sample_patch();
    let text = toml::to_string(&patch)?;
    assert_eq!(ThemePatch::from_toml(&text)?, patch, "{text}");
    let json = serde_json::to_string(&patch)?;
    assert_eq!(serde_json::from_str::<ThemePatch>(&json)?, patch, "{json}");
    let text = toml::to_string(&ThemePatch::new())?;
    assert_eq!(ThemePatch::from_toml(&text)?, ThemePatch::new());
    Ok(())
}

/// Every key KDE spec §2 adds, read from a theme file and applied, each
/// with a value its base does not state.
const NEW_KEYS: &str = r##"
name = "new keys"
base = "kde-breeze"

[typography]
composition_underline = { kind = "underline", thickness = 1.0 }
mnemonic_underline = "always"

[colors]
spelling_error = "#00ff00"

[layout]
scroll_edge_fade = true
scroll_chaining = false
overscroll = true

[marks]
check = { lines = [[[0.25, 0.5], [0.4, 0.65], [0.75, 0.3]]], round = false }
mixed = { boxes = [[0.25, 0.45, 0.5, 0.1]], corner_radius = 0.0 }

[timings]
tooltip_reshow_delay_ms = 30
tooltip_linger_ms = 400
tooltip_hide_per_char = { ms = 50, after_chars = 80 }
menu_hover_close_ms = 450
spin_repeat_delay_ms = 300
spin_repeat_interval_ms = 100

[widgets.button]
even_label_box = false

[[widgets.button.rules]]
body.stroke_inset = 0.25

[widgets.input]
step_buttons = { column = { inset = 1.0, width = 16.0, height = 18.0 } }
text_box_height = 21.0
wheel_steps = false

[[widgets.input.rules]]
states = ["hover"]
step_arrow.color = "#00ff00"

[widgets.slider]
tick_length_above_only = 5.0

[widgets.dialog]
button_align = "center"
button_roles = ["reject", "apply", "accept", "action"]
default_button = { role = "accept" }
entrance_distance = 8.0
entrance_transition = { duration_ms = 250, delay_ms = 0, timing = "quad_in_out" }
button_icons = false
header_padding = { top = 1.0, right = 2.0, bottom = 3.0, left = 4.0 }
footer_padding = { top = 4.0, right = 3.0, bottom = 2.0, left = 1.0 }
header_footer_from_outer_edge = false
area_line = { width = 1.0, color = "#00ff00" }
close_button = false
exit_transition = { duration_ms = 300, delay_ms = 0, timing = "quart_out" }
window_margin = 12.0
width_from_content = false

[widgets.popover]
exit_transition = { duration_ms = 300, delay_ms = 0, timing = "quart_out" }

[widgets.calendar]
holiday = "#0000ff"
title.color = "#00ff00"
cell_min_height = 30.0
cell_extra_width = 4.0
highlight_margin = { top = 2.0, right = 3.0, bottom = 2.0, left = 3.0 }
refused_day_fill = "#ff0000"
refused_day_hover_fill = "#00ff00"
year_popup = { fill = "#0000ff", padding = { top = 4.0, right = 5.0, bottom = 4.0, left = 5.0 } }
popup = { fill = "#00ff00" }
year_bevel = { light = "#ff0000", mid = "#00ff00", dark = "#0000ff", line_width = 2.0, mid_width = 1.0 }
year_field_chars = 12.0

[[widgets.checkbox.rules]]
container.padding = { top = 1.0, right = 2.0, bottom = 3.0, left = 4.0 }
indicator.fades = [
    { flags = ["focused"], unless = ["disabled"], properties = ["fill", "stroke"], drawn = "both", transition = { duration_ms = 150, delay_ms = 0, timing = "linear" } },
]

[[widgets.radio.rules]]
container.padding = { top = 4.0, right = 3.0, bottom = 2.0, left = 1.0 }

[widgets.menu]
check_style = "mark"
check_column = [20.0, 4.0]
submenu_offset = [-3.0, 0.0]
section_label.color = "#0000ff"
section = { padding = { top = 1.0, right = 2.0, bottom = 3.0, left = 4.0 }, min_height = 22.0, gap = 5.0 }
arrow_column = [2.0, 18.0]
label_inset = 12.0
exit_transition = { duration_ms = 300, delay_ms = 0, timing = "quart_out" }

[widgets.list]
grid_shown = false
alternate_rows = true
ascending_arrow_up = false
icon_inset = 3.0
icon_text_gap = 9.0
icon_size = 20.0
icon_room = 4.0
sort_arrow_gap = 6.0
header_align = "start"
grid_color_disabled = "#ff0000"
grid_line_after_last_column = false
rows_end_at_last_column = false
selected_edge_fills = [{ scale = 1.25, edge = "top", cover = 0.75, focused = "#ff0000", unfocused = "#00ff00" }]

[[widgets.list.rules]]
header_rest.fill = "#00ff00"

[[widgets.list.rules]]
states = ["focused"]
item_focus = { fill = "#0000ff", margin = { top = 1.0, right = 2.0, bottom = 1.0, left = 2.0 } }

[[widgets.list.rules]]
states = ["hover"]
sort_arrow.color = "#0000ff"

[[widgets.list.rules]]
states = ["disabled"]
item_icon = { opacity = 0.25, rendering_mode = "grayscale" }

[widgets.sidebar]
width = { fixed = 200.0 }
icon_inset = 3.0
icon_text_gap = 8.0
icon_room = 3.0

[[widgets.sidebar.rules]]
states = ["focused"]
item_focus = { fill = "#00ff00", margin = { top = 2.0, right = 1.0, bottom = 2.0, left = 1.0 } }

[widgets.toolbar]
button_focus = "tab"
button_label_spaces = 3.0

[[widgets.toolbar.rules]]
states = ["focused"]
button_icon.rendering_mode = "lightened"

[widgets.combo_box]
text_end_room = 33.0
edit_arrow_inset = 1.0
arrow_inset = 0.5
edit_height = 30.0
row_padding = { top = 2.0, right = 6.0, bottom = 2.0, left = 6.0 }
first_row_padding = { top = 2.0, right = 6.0, bottom = 3.0, left = 6.0 }
max_rows = 7
swatch = { field_inset = { top = 1.0, right = -2.0, bottom = 1.0, left = 0.0 }, row_inset = 4.0, radius = 1.0, highlight_margin = { top = 2.0, right = 3.0, bottom = 2.0, left = 3.0 }, text_inset = 2.0, dark_text_above = 0.25, max_rows = 5 }
list_exit_transition = { duration_ms = 300, delay_ms = 0, timing = "quart_out" }
list_enter_reaches_parent = false

[[widgets.combo_box.rules]]
list.padding = { top = -1.0, right = 0.0, bottom = -1.0, left = 0.0 }
placeholder.color = "#ff0000"

[[widgets.combo_box.rules]]
states = ["hover"]
item.fill = "#00ff00"
item_label.color = "#0000ff"

[widgets.segmented_control]
segment_gap = -2.0
segment_at_least_square = false

[widgets.tooltip]
glides = true
exit_transition = { duration_ms = 300, delay_ms = 0, timing = "quart_out" }

[widgets.spinner]
kind = "arc"
room = 2.0
icon_sizes = [12.0, 24.0]
disabled_color = "#00ff00"
fade = { duration_ms = 300, delay_ms = 0, timing = "quart_out" }

[widgets.progress_bar]
indeterminate_stripes = { width = 10.0, color = "#ff0000", disabled_color = "#00ff00" }
label_gap = 7.0
label_end_inset = 3.0

[[widgets.progress_bar.rules]]
label.color = "#0000ff"

[widgets.group_box]
title_align = "start"
title_padding = { top = 1.0, right = 2.0, bottom = 3.0, left = 4.0 }

[[widgets.group_box.rules]]
container.fill = "#00ff00"

[widgets.message]
icon_text_gap = 6.0
fill_corners = 2

[[widgets.message.rules]]
variant = "warning"
container.fill = "#ff0000"

[[widgets.tag.rules]]
states = ["checked"]
label.color = "#0000ff"

[[widgets.badge.rules]]
variant = "error"
container.stroke = { width = 2.0, color = "#00ff00" }

[widgets.breadcrumb]
arrow_room = 12.0

[[widgets.breadcrumb.rules]]
states = ["selected"]
item_label.color = "#ff0000"
item_label.weight = 400
item_label.centre_baseline = 3.5
item_label.line_gap = -1.0
"##;

/// `layout.popup_placement` read from a theme file over a base that states none.
#[test]
fn a_theme_file_states_the_popup_placement() -> TestResult {
    let file =
        "name = \"popups\"\nbase = \"adwaita\"\n\n[layout]\npopup_placement = \"global_rounded\"\n";
    let resolved = Theme::from_toml(file)?.resolve_current();
    assert_eq!(
        resolved.layout.popup_placement,
        Some(PopupPlacement::GlobalRounded)
    );
    let base = Theme::preset(Preset::Adwaita).resolve_current();
    assert_eq!(base.layout.popup_placement, None);
    Ok(())
}

/// `dialog.title_placement` read from a theme file over a base that states none.
#[test]
fn a_theme_file_states_the_dialog_title_placement() -> TestResult {
    let file = "name = \"titles\"\nbase = \"adwaita\"\n\n[widgets.dialog]\n\
                title_placement = \"rounded_half_up\"\n";
    let resolved = Theme::from_toml(file)?.resolve_current();
    assert_eq!(
        resolved.dialog.title_placement,
        Some(crate::DialogTitlePlacement::RoundedHalfUp)
    );
    let base = Theme::preset(Preset::Adwaita).resolve_current();
    assert_eq!(base.dialog.title_placement, None);
    Ok(())
}

/// `list.header_line_placement` read from a theme file over a base that states none; a file
/// that states a header separator's fill alone does not state it.
#[test]
fn a_theme_file_states_the_header_line_placement() -> TestResult {
    let file = "name = \"headers\"\nbase = \"adwaita\"\n\n[widgets.list]\n\
                header_line_placement = \"aliased_clipped\"\n";
    let resolved = Theme::from_toml(file)?.resolve_current();
    assert_eq!(
        resolved.list.header_line_placement,
        Some(crate::HeaderLinePlacement::AliasedClipped)
    );
    let base = Theme::preset(Preset::Adwaita).resolve_current();
    assert_eq!(base.list.header_line_placement, None);
    let separator = "name = \"separators\"\nbase = \"adwaita\"\n\n[[widgets.list.rules]]\n\
                     header_separator.fill = \"#00ff00\"\n";
    let resolved = Theme::from_toml(separator)?.resolve_current();
    assert_eq!(resolved.list.header_line_placement, None);
    Ok(())
}

/// `layout.context_menu_dismissal`, each by its name, read from a theme file over a base that states
/// none.
#[test]
fn a_theme_file_states_the_context_menu_dismissal() -> TestResult {
    for (name, want) in [
        (
            "outside_press_consumed",
            ContextMenuDismissal::OutsidePressConsumed,
        ),
        (
            "left_press_consumed",
            ContextMenuDismissal::LeftPressConsumed,
        ),
    ] {
        let file = format!(
            "name = \"menus\"\nbase = \"ios-13\"\n\n[layout]\ncontext_menu_dismissal = \"{name}\"\n"
        );
        let resolved = Theme::from_toml(&file)?.resolve_current();
        assert_eq!(resolved.layout.context_menu_dismissal, Some(want));
    }
    let base = Theme::preset(Preset::Ios13).resolve_current();
    assert_eq!(base.layout.context_menu_dismissal, None);
    Ok(())
}

/// `widgets.rich_text` read from a theme file over a base that states none (backlog 5481).
#[test]
fn a_theme_file_states_rich_text() -> TestResult {
    let file = "name = \"documents\"\nbase = \"adwaita\"\n\n[widgets.rich_text]\n\
                number_align = \"end\"\nlist_indent = 30.0\nbullet_gap = 4.0\n\
                code = { fill = \"#ff0000\" }\n\
                quote = { margin = { top = 0.0, right = 20.0, bottom = 0.0, left = 20.0 } }\n";
    let resolved = Theme::from_toml(file)?.resolve_current();
    let r = &resolved.rich_text;
    assert_eq!(r.number_align, Some(TitleAlign::End));
    assert_eq!((r.list_indent, r.bullet_gap), (Some(30.0), Some(4.0)));
    assert_eq!(r.code.fill, Paint::Solid(RED));
    assert_eq!(r.quote.margin.left, 20.0);
    let base = Theme::preset(Preset::Adwaita).resolve_current();
    assert_eq!(base.rich_text.list_indent, None);
    Ok(())
}

/// Rich text's headings read from a theme file, all six in order, with its rule, table, table
/// cell, table header, link and task box; a list of headings shorter or longer than six is
/// refused.
#[test]
fn a_theme_file_states_rich_text_s_headings_and_blocks() -> TestResult {
    let file = |headings: &str| {
        format!(
            "name = \"documents\"\nbase = \"adwaita\"\n\n[widgets.rich_text]\n\
             headings = [{headings}]\n\
             rule = {{ fill = \"#ff0000\" }}\n\
             table = {{ margin = {{ top = 4.0, right = 0.0, bottom = 4.0, left = 0.0 }} }}\n\
             table_cell = {{ padding = {{ top = 1.0, right = 2.0, bottom = 1.0, left = 2.0 }} }}\n\
             table_header = {{ weight = 700 }}\n\
             link = {{ color = \"#0000ff\" }}\n\
             task_box = {{ fill = \"#00ff00\" }}\n"
        )
    };
    let six = "{ size_px = 30.0 }, {}, {}, {}, {}, { size_px = 12.0 }";
    let resolved = Theme::from_toml(&file(six))?.resolve_current();
    let r = &resolved.rich_text;
    let first = r.headings.first().map(|heading| heading.size_px);
    let last = r.headings.last().map(|heading| heading.size_px);
    assert_eq!((first, last), (Some(30.0), Some(12.0)));
    assert_eq!(r.rule.fill, Paint::Solid(RED));
    assert_eq!(r.table.margin, Edges::new(4.0, 0.0, 4.0, 0.0));
    assert_eq!(r.table_cell.padding, Edges::new(1.0, 2.0, 1.0, 2.0));
    assert_eq!(r.table_header.weight, 700);
    assert_eq!(r.link.color, BLUE);
    assert_eq!(r.task_box.fill, Paint::Solid(GREEN));
    assert!(Theme::from_toml(&file("{}, {}, {}, {}, {}")).is_err());
    assert!(Theme::from_toml(&file("{}, {}, {}, {}, {}, {}, {}")).is_err());
    Ok(())
}

/// `layout.overlay_dialog_placement` read from a theme file over a base that states none.
#[test]
fn a_theme_file_states_the_overlay_dialog_placement() -> TestResult {
    let file = "name = \"dialogs\"\nbase = \"adwaita\"\n\n[layout]\noverlay_dialog_placement = \"rounded_half_up\"\n";
    let resolved = Theme::from_toml(file)?.resolve_current();
    assert_eq!(
        resolved.layout.overlay_dialog_placement,
        Some(OverlayDialogPlacement::RoundedHalfUp)
    );
    let base = Theme::preset(Preset::Adwaita).resolve_current();
    assert_eq!(base.layout.overlay_dialog_placement, None);
    Ok(())
}

/// `layout.raster_rule` read from a theme file over a base that states none; a file that
/// states a thin separator alone does not state it.
#[test]
fn a_theme_file_states_the_raster_rule() -> TestResult {
    let file = "name = \"raster\"\nbase = \"adwaita\"\n\n[layout]\nraster_rule = \"qt_raster\"\n";
    let resolved = Theme::from_toml(file)?.resolve_current();
    assert_eq!(
        resolved.layout.raster_rule,
        Some(crate::RasterRule::QtRaster)
    );
    let base = Theme::preset(Preset::Adwaita).resolve_current();
    assert_eq!(base.layout.raster_rule, None);
    let thin = "name = \"thin\"\nbase = \"adwaita\"\n\n[widgets.separator]\nthickness = 0.5\n";
    let resolved = Theme::from_toml(thin)?.resolve_current();
    assert_eq!(resolved.layout.raster_rule, None);
    Ok(())
}

/// A test that a datum is read from a theme file's `$section` over a base that states none (ios-13),
/// and that a file stating `$other` alone in the same section does not state it.
macro_rules! a_theme_file_states {
    ($(#[$doc:meta])* $name:ident: $($field:ident).+ = $value:expr; $section:literal, $key:literal; $other:literal) => {
        $(#[$doc])*
        #[test]
        fn $name() -> TestResult {
            let file = format!("name = \"stated\"\nbase = \"ios-13\"\n\n[{}]\n{}\n", $section, $key);
            let resolved = Theme::from_toml(&file)?.resolve_current();
            assert_eq!(resolved.$($field).+, Some($value));
            let base = Theme::preset(Preset::Ios13).resolve_current();
            assert_eq!(base.$($field).+, None);
            let other = format!("name = \"other\"\nbase = \"ios-13\"\n\n[{}]\n{}\n", $section, $other);
            let resolved = Theme::from_toml(&other)?.resolve_current();
            assert_eq!(resolved.$($field).+, None);
            Ok(())
        }
    };
}

a_theme_file_states! {
    /// `combo_box.edit_list_as_plain`; the list's Enter alone states none.
    a_theme_file_states_the_combo_box_edit_list_as_plain:
    combo_box.edit_list_as_plain = true;
    "widgets.combo_box", "edit_list_as_plain = true"; "list_enter_reaches_parent = true"
}

a_theme_file_states! {
    /// `combo_box.edit_focus`; the list's place alone states none.
    a_theme_file_states_the_combo_box_edit_focus:
    combo_box.edit_focus = FocusIndicator::new(
        FocusKind::Ring,
        Stroke::uniform(1.0, BLUE),
        Stroke::None,
        0.0,
        Some(Corners::uniform(5.5)),
        None,
    );
    "widgets.combo_box",
    "edit_focus = { kind = \"ring\", stroke = { width = 1.0, color = \"#0000ff\" }, \
     inner_stroke = \"none\", offset = 0.0, corners = 5.5 }";
    "edit_list_as_plain = true"
}

a_theme_file_states! {
    /// `combo_box.edit_arrow_focus`; the text's ring alone states none.
    a_theme_file_states_the_combo_box_edit_arrow_focus:
    combo_box.edit_arrow_focus = FocusIndicator::new(
        FocusKind::Ring,
        Stroke::uniform(1.0, BLUE),
        Stroke::None,
        0.0,
        Some(Corners::uniform(5.5)),
        None,
    );
    "widgets.combo_box",
    "edit_arrow_focus = { kind = \"ring\", stroke = { width = 1.0, color = \"#0000ff\" }, \
     inner_stroke = \"none\", offset = 0.0, corners = 5.5 }";
    "edit_focus = { kind = \"ring\", stroke = { width = 1.0, color = \"#0000ff\" }, \
     inner_stroke = \"none\", offset = 0.0, corners = 5.5 }"
}

a_theme_file_states! {
    /// `expander.arrow_focus`; no gap between the arrow and the text alone states none.
    a_theme_file_states_the_expander_arrow_focus:
    expander.arrow_focus = FocusIndicator::new(
        FocusKind::Ring,
        Stroke::uniform(1.0, BLUE),
        Stroke::None,
        1.0,
        Some(Corners::uniform(5.5)),
        None,
    );
    "widgets.expander",
    "arrow_focus = { kind = \"ring\", stroke = { width = 1.0, color = \"#0000ff\" }, \
     inner_stroke = \"none\", offset = 1.0, corners = 5.5 }";
    "arrow_gap = 0.0"
}

a_theme_file_states! {
    /// `button.icon_inset`; an even label box alone states none.
    a_theme_file_states_the_button_icon_inset:
    button.icon_inset = 8.0;
    "widgets.button", "icon_inset = 8.0"; "even_label_box = true"
}

a_theme_file_states! {
    /// `list.sorted_header_weight`; the sort arrow's gap alone states none.
    a_theme_file_states_the_list_sorted_header_weight:
    list.sorted_header_weight = 600;
    "widgets.list", "sorted_header_weight = 600"; "sort_arrow_gap = 4.0"
}

a_theme_file_states! {
    /// `sidebar.section_header_height`; the room above the heading alone states none.
    a_theme_file_states_the_sidebar_section_header_height:
    sidebar.section_header_height = 19.0;
    "widgets.sidebar", "section_header_height = 19.0"; "section_header_room_above = 13.0"
}

a_theme_file_states! {
    /// `sidebar.section_header_room_above`; the heading's height alone states none.
    a_theme_file_states_the_sidebar_section_header_room_above:
    sidebar.section_header_room_above = 13.0;
    "widgets.sidebar", "section_header_room_above = 13.0"; "section_header_height = 19.0"
}

a_theme_file_states! {
    /// `sidebar.section_header_inset`; the heading's height alone states none.
    a_theme_file_states_the_sidebar_section_header_inset:
    sidebar.section_header_inset = 16.0;
    "widgets.sidebar", "section_header_inset = 16.0"; "section_header_height = 19.0"
}

a_theme_file_states! {
    /// `radio.dot_reveal`; a hover line over the circle alone states none.
    a_theme_file_states_the_radio_dot_reveal:
    radio.dot_reveal = crate::DotReveal::BreezeGrow;
    "widgets.radio", "dot_reveal = \"breeze_grow\""; "hover_line_over = true"
}

a_theme_file_states! {
    /// `switch.slide_fill`; a thumb's inset alone states none.
    a_theme_file_states_the_switch_slide_fill:
    switch.slide_fill = crate::SlideFill::BreezeTrack;
    "widgets.switch", "slide_fill = \"breeze_track\""; "thumb_inset = 0.0"
}

a_theme_file_states! {
    /// `button.interaction`; an even label box alone states none.
    a_theme_file_states_the_button_interaction:
    button.interaction = crate::ButtonInteraction::QAbstractButton;
    "widgets.button", "interaction = \"q_abstract_button\""; "even_label_box = true"
}

a_theme_file_states! {
    /// `dialog.interaction`; a stacking button row alone states none.
    a_theme_file_states_the_dialog_interaction:
    dialog.interaction = crate::DialogInteraction::QDialog;
    "widgets.dialog", "interaction = \"q_dialog\""; "button_row_stacks = false"
}

a_theme_file_states! {
    /// `dialog.interaction` Kirigami's; a stacking button row alone states none.
    a_theme_file_states_the_kirigami_dialog_interaction:
    dialog.interaction = crate::DialogInteraction::KirigamiDialog;
    "widgets.dialog", "interaction = \"kirigami_dialog\""; "button_row_stacks = false"
}

a_theme_file_states! {
    /// `dialog.button_row_shares`; a button row kept in one row alone states none.
    a_theme_file_states_the_dialog_button_row_shares:
    dialog.button_row_shares = crate::DialogButtonShares::EqualUpToNatural;
    "widgets.dialog", "button_row_shares = \"equal_up_to_natural\""; "button_row_stacks = false"
}

a_theme_file_states! {
    /// `calendar.interaction`; the popup's date actions alone state none.
    a_theme_file_states_the_calendar_interaction:
    calendar.interaction = crate::CalendarInteraction::KDatePicker;
    "widgets.calendar", "interaction = \"k_date_picker\""; "popup_date_actions = true"
}

a_theme_file_states! {
    /// `tooltip.dismissal`; a gliding tooltip alone states none.
    a_theme_file_states_the_tooltip_dismissal:
    tooltip.dismissal = crate::TooltipDismissal::QToolTip;
    "widgets.tooltip", "dismissal = \"q_tool_tip\""; "glides = false"
}

/// `tab.interaction`; a gap between the tabs alone states none (on Windows 11, which states no
/// tab interaction, as adwaita now does, GN-81).
#[test]
fn a_theme_file_states_the_tab_interaction() -> TestResult {
    let file =
        |key: &str| format!("name = \"stated\"\nbase = \"windows-11\"\n\n[widgets.tab]\n{key}\n");
    let resolved = Theme::from_toml(&file("interaction = \"q_tab_bar\""))?.resolve_current();
    assert_eq!(
        resolved.tab.interaction,
        Some(crate::TabInteraction::QTabBar)
    );
    let base = Theme::preset(Preset::Windows11).resolve_current();
    assert_eq!(base.tab.interaction, None);
    let resolved = Theme::from_toml(&file("item_gap = 2.0"))?.resolve_current();
    assert_eq!(resolved.tab.interaction, None);
    let resolved = Theme::from_toml(&file("interaction = \"gtk_notebook\""))?.resolve_current();
    assert_eq!(
        resolved.tab.interaction,
        Some(crate::TabInteraction::GtkNotebook)
    );
    Ok(())
}

a_theme_file_states! {
    /// `slider.interaction`; a tick length alone states none.
    a_theme_file_states_the_slider_interaction:
    slider.interaction = crate::SliderInteraction::QSlider;
    "widgets.slider", "interaction = \"q_slider\""; "tick_length = 4.0"
}

a_theme_file_states! {
    /// `scrollbar.interaction`; an idle line weight alone states none.
    a_theme_file_states_the_scrollbar_interaction:
    scrollbar.interaction = crate::ScrollbarInteraction::QScrollBar;
    "widgets.scrollbar", "interaction = \"q_scroll_bar\""; "idle_line_weight = 0.5"
}

a_theme_file_states! {
    /// `list.interaction`; the stripes alone state none.
    a_theme_file_states_the_list_interaction:
    list.interaction = crate::ListInteraction::QtItemView;
    "widgets.list", "interaction = \"qt_item_view\""; "alternate_rows = true"
}

a_theme_file_states! {
    /// `sidebar.interaction`; the width alone states none.
    a_theme_file_states_the_sidebar_interaction:
    sidebar.interaction = crate::SidebarInteraction::KPageView;
    "widgets.sidebar", "interaction = \"k_page_view\""; "width = { fixed = 200.0 }"
}

a_theme_file_states! {
    /// `menu.interaction`; a label inset alone states none.
    a_theme_file_states_the_menu_interaction:
    menu.interaction = crate::MenuInteraction::QMenu;
    "widgets.menu", "interaction = \"q_menu\""; "label_inset = 4.0"
}

a_theme_file_states! {
    /// `combo_box.interaction`; a row limit alone states none.
    a_theme_file_states_the_combo_box_interaction:
    combo_box.interaction = crate::ComboBoxInteraction::QComboBox;
    "widgets.combo_box", "interaction = \"q_combo_box\""; "max_rows = 5"
}

a_theme_file_states! {
    /// `input.interaction`; the wheel alone states none.
    a_theme_file_states_the_input_interaction:
    input.interaction = crate::InputInteraction::QLineEdit;
    "widgets.input", "interaction = \"q_line_edit\""; "wheel_steps = true"
}

a_theme_file_states! {
    /// `timings.row_reveal_extra_ms`; a spin repeat alone states none.
    a_theme_file_states_the_row_reveal_extra:
    timings.row_reveal_extra_ms = 100;
    "timings", "row_reveal_extra_ms = 100"; "spin_repeat_delay_ms = 300"
}

a_theme_file_states! {
    /// `toolbar.item_centring`; the items' gap alone states none.
    a_theme_file_states_the_toolbar_item_centring:
    toolbar.item_centring = crate::WholePixelCentring::OddPixelBelow;
    "widgets.toolbar", "item_centring = \"odd_pixel_below\""; "item_gap = 2.0"
}

a_theme_file_states! {
    /// `menu.label_centring`; a label inset alone states none.
    a_theme_file_states_the_menu_label_centring:
    menu.label_centring = crate::WholePixelCentring::OddPixelBelow;
    "widgets.menu", "label_centring = \"odd_pixel_below\""; "label_inset = 4.0"
}

a_theme_file_states! {
    /// `badge.icon_text_gap`; the message's gap alone states none.
    a_theme_file_states_the_badge_icon_text_gap:
    badge.icon_text_gap = 4.0;
    "widgets.badge", "icon_text_gap = 4.0"; "[widgets.message]\nicon_text_gap = 6.0"
}

a_theme_file_states! {
    /// `progress_bar.label_layout`; the label's gap alone states none.
    a_theme_file_states_the_progress_label_layout:
    progress_bar.label_layout = crate::ProgressLabelLayout::QProgressBar;
    "widgets.progress_bar", "label_layout = \"q_progress_bar\""; "label_gap = 4.0"
}

a_theme_file_states! {
    /// `progress_bar.short_fill`; the label's layout alone states none.
    a_theme_file_states_the_progress_short_fill:
    progress_bar.short_fill = crate::ProgressShortFill::BreezeCut;
    "widgets.progress_bar", "short_fill = \"breeze_cut\""; "label_layout = \"q_progress_bar\""
}

a_theme_file_states! {
    /// `checkbox.check_reveal`; the hover line alone states none.
    a_theme_file_states_the_check_reveal:
    checkbox.check_reveal = crate::MarkReveal::DrawnAlong;
    "widgets.checkbox", "check_reveal = \"drawn_along\""; "hover_line_over = true"
}

a_theme_file_states! {
    /// `tag.remove_gap`; the message's gap alone states none.
    a_theme_file_states_the_tag_remove_gap:
    tag.remove_gap = 4.0;
    "widgets.tag", "remove_gap = 4.0"; "[widgets.message]\nicon_text_gap = 6.0"
}

a_theme_file_states! {
    /// `rich_text.layout`; the bullet's gap alone states none.
    a_theme_file_states_the_rich_text_layout:
    rich_text.layout = crate::RichTextLayout::QTextDocument;
    "widgets.rich_text", "layout = \"q_text_document\""; "bullet_gap = 3.0"
}

a_theme_file_states! {
    /// `rich_text.block_spacing`; the bullet's gap alone states none.
    a_theme_file_states_the_rich_text_block_spacing:
    rich_text.block_spacing = 6.0;
    "widgets.rich_text", "block_spacing = 6.0"; "bullet_gap = 3.0"
}

a_theme_file_states! {
    /// `input.caret_typing`; the wheel's steps alone state none.
    a_theme_file_states_the_input_caret_typing:
    input.caret_typing = crate::CaretTyping::SolidUntilRelease;
    "widgets.input", "caret_typing = \"solid_until_release\""; "wheel_steps = true"
}

a_theme_file_states! {
    /// `message.icon_centred_up_to`; the message's gap alone states none.
    a_theme_file_states_the_message_icon_centred_up_to:
    message.icon_centred_up_to = 37.0;
    "widgets.message", "icon_centred_up_to = 37.0"; "icon_text_gap = 6.0"
}

a_theme_file_states! {
    /// `timings.long_press_clicks`; the row reveal's extra alone states none.
    a_theme_file_states_the_long_press_clicks:
    timings.long_press_clicks = true;
    "timings", "long_press_clicks = true"; "row_reveal_extra_ms = 100"
}

a_theme_file_states! {
    /// `timings.tab_slide`; the long press alone states none.
    a_theme_file_states_the_tab_slide:
    timings.tab_slide = Transition {
        duration_ms: 250,
        delay_ms: 0,
        timing: Timing::QuadInOut,
    };
    "timings", "tab_slide = { duration_ms = 250, delay_ms = 0, timing = \"quad_in_out\" }";
    "long_press_clicks = true"
}

/// A theme file's `timings.tab_slide` of 0 steps is refused, as a part's transition is.
#[test]
fn a_theme_file_s_tab_slide_of_no_steps_is_refused() {
    let file = "name = \"stated\"\nbase = \"adwaita\"\n\n[timings]\n\
                tab_slide = { duration_ms = 250, delay_ms = 0, timing = { steps = 0 } }\n";
    assert!(Theme::from_toml(file).is_err());
}

a_theme_file_states! {
    /// `calendar.table_placement`; the holiday colour alone states none.
    a_theme_file_states_the_calendar_table_placement:
    calendar.table_placement = crate::DateTablePlacement::KDateTable;
    "widgets.calendar", "table_placement = \"k_date_table\""; "holiday = \"#0000ff\""
}

/// `typography.mnemonic_line` read from a theme file over a base that states none; a file that
/// states the mnemonics' mode alone does not state it.
#[test]
fn a_theme_file_states_the_mnemonic_line() -> TestResult {
    let file =
        "name = \"lines\"\nbase = \"windows-11\"\n\n[typography]\nmnemonic_line = \"qt_band\"\n";
    let resolved = Theme::from_toml(file)?.resolve_current();
    assert_eq!(
        resolved.typography.mnemonic_line,
        Some(crate::MnemonicLinePlacement::QtBand)
    );
    let base = Theme::preset(Preset::Windows11).resolve_current();
    assert_eq!(base.typography.mnemonic_line, None);
    let mode = "name = \"mode\"\nbase = \"windows-11\"\n\n[typography]\nmnemonic_underline = \"while_alt_held\"\n";
    let resolved = Theme::from_toml(mode)?.resolve_current();
    assert_eq!(resolved.typography.mnemonic_line, None);
    Ok(())
}

/// `typography.text_metrics` read from a theme file over a base that states none; a file that
/// states a combo box's text end room alone does not state it.
#[test]
fn a_theme_file_states_the_text_metrics() -> TestResult {
    let file = "name = \"metrics\"\nbase = \"windows-11\"\n\n[typography]\ntext_metrics = \"qt_font_metrics\"\n";
    let resolved = Theme::from_toml(file)?.resolve_current();
    assert_eq!(
        resolved.typography.text_metrics,
        Some(crate::TextMetrics::QtFontMetrics)
    );
    let base = Theme::preset(Preset::Windows11).resolve_current();
    assert_eq!(base.typography.text_metrics, None);
    let room =
        "name = \"room\"\nbase = \"windows-11\"\n\n[widgets.combo_box]\ntext_end_room = 38.0\n";
    let resolved = Theme::from_toml(room)?.resolve_current();
    assert_eq!(resolved.typography.text_metrics, None);
    Ok(())
}

#[test]
fn every_new_key_reads_and_applies() -> TestResult {
    let resolved = Theme::from_toml(NEW_KEYS)?.resolve_current();
    assert_eq!(
        resolved.typography.composition_underline,
        Some(TextDecoration {
            kind: DecorationKind::Underline,
            color: None,
            thickness: Some(1.0),
        })
    );
    assert_eq!(resolved.colors.spelling_error, Some(GREEN));
    assert_eq!(resolved.layout.scroll_edge_fade, Some(true));
    assert_eq!(resolved.layout.scroll_chaining, Some(false));
    assert_eq!(resolved.layout.overscroll, Some(true));
    assert_eq!(
        resolved.marks.check,
        Some(MarkShape::Lines {
            lines: Arc::from([Arc::from([[0.25, 0.5], [0.4, 0.65], [0.75, 0.3]])]),
            round: false,
        })
    );
    assert_eq!(
        resolved.marks.mixed,
        Some(MarkShape::Boxes {
            boxes: Arc::from([[0.25, 0.45, 0.5, 0.1]]),
            corner_radius: 0.0,
        })
    );
    assert_eq!(
        resolved.marks.arrow,
        Theme::preset(Preset::KdeBreeze)
            .resolve_current()
            .marks
            .arrow
    );
    assert_eq!(resolved.timings.tooltip_reshow_delay_ms, Some(30));
    assert_eq!(resolved.timings.tooltip_linger_ms, Some(400));
    assert_eq!(resolved.timings.menu_hover_close_ms, Some(450));
    assert_eq!(resolved.timings.spin_repeat_delay_ms, Some(300));
    assert_eq!(resolved.timings.spin_repeat_interval_ms, Some(100));
    assert_eq!(
        resolved.timings.tooltip_hide_per_char,
        Some(TooltipCharTime::new(50, 80))
    );

    assert_eq!(
        resolved.input.step_buttons,
        Some(StepButtons::Column {
            inset: 1.0,
            width: 16.0,
            height: 18.0,
        })
    );
    assert_eq!(resolved.button.even_label_box, Some(false));
    assert_eq!(resolved.input.text_box_height, Some(21.0));
    assert_eq!(resolved.input.wheel_steps, Some(false));
    assert_eq!(resolved.input.step_arrow(WidgetState::HOVER).color, GREEN);
    assert_eq!(resolved.slider.tick_length_above_only, Some(5.0));

    let dialog = &resolved.dialog;
    assert_eq!(dialog.entrance_distance, Some(8.0));
    assert_eq!(
        dialog.entrance_transition,
        Some(Transition {
            duration_ms: 250,
            delay_ms: 0,
            timing: Timing::QuadInOut,
        })
    );
    assert_eq!(dialog.button_icons, Some(false));
    assert_eq!(dialog.button_align, Some(DialogButtonAlign::Center));
    assert_eq!(
        dialog.button_roles.as_deref(),
        Some(
            &[
                DialogButtonRole::Reject,
                DialogButtonRole::Apply,
                DialogButtonRole::Accept,
                DialogButtonRole::Action,
            ][..]
        )
    );
    assert_eq!(
        dialog.default_button,
        Some(DialogDefaultButton::Role(DialogButtonRole::Accept))
    );
    assert_eq!(dialog.header_padding, Some(Edges::new(1.0, 2.0, 3.0, 4.0)));
    assert_eq!(dialog.footer_padding, Some(Edges::new(4.0, 3.0, 2.0, 1.0)));
    assert_eq!(
        dialog.area_line,
        Some(Stroke::Uniform {
            width: 1.0,
            color: GREEN,
            align: StrokeAlign::default(),
        })
    );
    assert_eq!(dialog.close_button, Some(false));
    assert_eq!(dialog.header_footer_from_outer_edge, Some(false));
    let quart = Some(Transition {
        duration_ms: 300,
        delay_ms: 0,
        timing: Timing::QuartOut,
    });
    assert_eq!(dialog.exit_transition, quart);
    assert_eq!(dialog.window_margin, Some(12.0));
    assert_eq!(dialog.width_from_content, Some(false));
    assert_eq!(resolved.menu.exit_transition, quart);
    assert_eq!(resolved.tooltip.exit_transition, quart);
    assert_eq!(resolved.popover.exit_transition, quart);
    assert_eq!(resolved.combo_box.list_exit_transition, quart);
    assert_eq!(resolved.combo_box.list_enter_reaches_parent, Some(false));
    assert_eq!(resolved.combo_box.text_end_room, Some(33.0));
    assert_eq!(resolved.combo_box.edit_arrow_inset, Some(1.0));
    assert_eq!(resolved.combo_box.arrow_inset, Some(0.5));
    assert_eq!(resolved.combo_box.edit_height, Some(30.0));
    assert_eq!(resolved.combo_box.placeholder(WidgetState::NONE).color, RED);
    assert_eq!(resolved.spinner.fade, quart);

    let calendar = &resolved.calendar;
    assert_eq!(calendar.holiday, Some(BLUE));
    assert_eq!(calendar.title.color, GREEN);
    assert_eq!(calendar.cell_min_height, Some(30.0));
    assert_eq!(calendar.cell_extra_width, Some(4.0));
    assert_eq!(
        calendar.highlight_margin,
        Some(Edges::new(2.0, 3.0, 2.0, 3.0))
    );
    assert_eq!(calendar.refused_day_fill, Some(RED));
    assert_eq!(calendar.refused_day_hover_fill, Some(GREEN));
    assert_eq!(calendar.year_popup.fill, Paint::Solid(BLUE));
    assert_eq!(calendar.year_popup.padding, Edges::new(4.0, 5.0, 4.0, 5.0));
    assert_eq!(calendar.popup.fill, Paint::Solid(GREEN));
    assert_eq!(
        calendar.year_bevel,
        Some(BevelFrame::new(RED, GREEN, BLUE, 2.0, 1.0))
    );
    assert_eq!(calendar.year_field_chars, Some(12.0));
    assert_eq!(
        resolved.checkbox.container(WidgetState::NONE).padding,
        Edges::new(1.0, 2.0, 3.0, 4.0)
    );
    assert_eq!(
        resolved.radio.container(WidgetState::NONE).padding,
        Edges::new(4.0, 3.0, 2.0, 1.0)
    );

    let menu = &resolved.menu;
    assert_eq!(menu.check_style, Some(MenuCheckStyle::Mark));
    assert_eq!(menu.check_column, Some([20.0, 4.0]));
    assert_eq!(menu.submenu_offset, Some([-3.0, 0.0]));
    assert_eq!(menu.section_label.color, BLUE);
    assert_eq!(
        menu.section,
        Some(MenuSection::new(Edges::new(1.0, 2.0, 3.0, 4.0), 22.0, 5.0))
    );
    assert_eq!(menu.arrow_column, Some([2.0, 18.0]));
    assert_eq!(menu.label_inset, Some(12.0));

    assert_eq!(resolved.list.grid_shown, Some(false));
    assert_eq!(resolved.list.alternate_rows, Some(true));
    assert_eq!(resolved.list.ascending_arrow_up, Some(false));
    assert_eq!(resolved.list.icon_inset, Some(3.0));
    assert_eq!(resolved.list.icon_text_gap, Some(9.0));
    assert_eq!(resolved.list.icon_size, Some(20.0));
    assert_eq!(resolved.list.icon_room, Some(4.0));
    assert_eq!(resolved.list.sort_arrow(WidgetState::HOVER).color, BLUE);
    let item_icon = resolved.list.item_icon(WidgetState::DISABLED);
    assert_eq!(item_icon.opacity, 0.25);
    assert_eq!(item_icon.rendering_mode, IconRenderingMode::Grayscale);
    let header_rest = resolved.list.header_rest(WidgetState::NONE);
    assert_eq!(header_rest.fill, Paint::Solid(GREEN));
    let item_focus = resolved.list.item_focus(WidgetState::FOCUS_VISIBLE);
    assert_eq!(item_focus.fill, Paint::Solid(BLUE));
    assert_eq!(item_focus.margin, Edges::new(1.0, 2.0, 1.0, 2.0));
    assert_eq!(
        resolved.list.item_focus(WidgetState::NONE).fill,
        Paint::None
    );
    assert_eq!(resolved.list.grid_color_disabled, Some(RED));
    assert_eq!(resolved.list.sort_arrow_gap, Some(6.0));
    assert_eq!(
        resolved.sidebar.width,
        Some(crate::SidebarWidth::Fixed(200.0))
    );
    assert_eq!(resolved.sidebar.icon_inset, Some(3.0));
    assert_eq!(resolved.sidebar.icon_text_gap, Some(8.0));
    assert_eq!(resolved.sidebar.icon_room, Some(3.0));
    let item_focus = resolved.sidebar.item_focus(WidgetState::FOCUS_VISIBLE);
    assert_eq!(item_focus.fill, Paint::Solid(GREEN));
    assert_eq!(item_focus.margin, Edges::new(2.0, 1.0, 2.0, 1.0));
    assert_eq!(
        resolved.sidebar.item_focus(WidgetState::NONE).fill,
        Paint::None
    );
    assert_eq!(resolved.list.header_align, Some(TitleAlign::Start));
    assert_eq!(resolved.list.grid_line_after_last_column, Some(false));
    assert_eq!(resolved.list.rows_end_at_last_column, Some(false));
    assert_eq!(
        resolved.list.selected_edge_fills.as_deref(),
        Some(
            [crate::SelectedEdgeFill::new(
                1.25,
                crate::RowEdge::Top,
                0.75,
                RED,
                GREEN
            )]
            .as_slice()
        )
    );
    assert_eq!(
        resolved.combo_box.swatch,
        Some(ColorSwatch::new(
            Edges::new(1.0, -2.0, 1.0, 0.0),
            4.0,
            1.0,
            Edges::new(2.0, 3.0, 2.0, 3.0),
            2.0,
            0.25,
            5
        ))
    );
    assert_eq!(
        resolved.toolbar.button_focus,
        Some(crate::ToolbarButtonFocus::Tab)
    );
    assert_eq!(resolved.toolbar.button_label_spaces, Some(3.0));
    assert_eq!(
        resolved
            .toolbar
            .button_icon(WidgetState::FOCUSED)
            .rendering_mode,
        IconRenderingMode::Lightened
    );
    assert_eq!(
        resolved.combo_box.row_padding,
        Some(Edges::new(2.0, 6.0, 2.0, 6.0))
    );
    assert_eq!(
        resolved.combo_box.first_row_padding,
        Some(Edges::new(2.0, 6.0, 3.0, 6.0))
    );
    assert_eq!(resolved.combo_box.max_rows, Some(7));
    assert_eq!(
        resolved
            .combo_box
            .list(StyleQuery::new(WidgetState::NONE))
            .padding,
        Edges::new(-1.0, 0.0, -1.0, 0.0)
    );
    assert_eq!(resolved.segmented_control.segment_gap, Some(-2.0));
    assert_eq!(
        resolved.segmented_control.segment_at_least_square,
        Some(false)
    );
    assert_eq!(
        resolved.combo_box.item_label(WidgetState::HOVER).color,
        BLUE
    );
    assert_eq!(resolved.tooltip.glides, Some(true));
    assert_eq!(resolved.spinner.kind, Some(SpinnerKind::Arc));
    assert_eq!(resolved.spinner.room, Some(2.0));
    assert_eq!(
        resolved.spinner.icon_sizes.as_deref(),
        Some(&[12.0, 24.0][..])
    );
    assert_eq!(resolved.spinner.disabled_color, Some(GREEN));
    let mut stripes = ProgressStripes::new(10.0, RED);
    stripes.disabled_color = Some(GREEN);
    assert_eq!(resolved.progress_bar.indeterminate_stripes, Some(stripes));
    let bar = &resolved.progress_bar;
    assert_eq!((bar.label_gap, bar.label_end_inset), (Some(7.0), Some(3.0)));
    assert_eq!(bar.label(WidgetState::NONE).color, BLUE);
    assert_eq!(resolved.group_box.title_align, Some(TitleAlign::Start));
    assert_eq!(
        resolved.group_box.title_padding,
        Some(Edges::new(1.0, 2.0, 3.0, 4.0))
    );
    assert_eq!(
        resolved.group_box.container(WidgetState::NONE).fill,
        Paint::Solid(GREEN)
    );
    assert_eq!(resolved.message.icon_text_gap, Some(6.0));
    assert_eq!(resolved.message.fill_corners, Some(Corners::uniform(2.0)));
    let warning = StatusQuery::from(StatusKind::Warning);
    assert_eq!(resolved.message.container(warning).fill, Paint::Solid(RED));
    assert_ne!(
        resolved
            .message
            .container(StatusQuery::from(StatusKind::Error))
            .fill,
        Paint::Solid(RED)
    );
    assert_eq!(resolved.tag.label(WidgetState::CHECKED).color, BLUE);
    assert_eq!(
        resolved
            .badge
            .container(StatusQuery::from(StatusKind::Error))
            .stroke,
        Stroke::uniform(2.0, GREEN)
    );
    assert_eq!(resolved.breadcrumb.arrow_room, Some(12.0));
    assert_eq!(
        resolved.breadcrumb.item_label(WidgetState::SELECTED).color,
        RED
    );
    let selected = resolved.breadcrumb.item_label(WidgetState::SELECTED);
    assert_eq!(selected.weight, 400);
    assert_eq!(selected.centre_baseline, Some(3.5));
    assert_eq!(selected.line_gap, Some(-1.0));
    assert_eq!(
        resolved
            .checkbox
            .indicator(WidgetState::NONE)
            .fades
            .as_deref(),
        Some(
            &[FlagFade::new(
                WidgetState::FOCUSED,
                WidgetState::DISABLED,
                PartStated::FILL | PartStated::STROKE,
                FadeDrawn::Both,
                Transition {
                    duration_ms: 150,
                    delay_ms: 0,
                    timing: Timing::Linear,
                },
            )][..]
        )
    );

    let base = Theme::preset(Preset::KdeBreeze).resolve_current();
    macro_rules! differs_from_base {
        ($($field:ident).+) => {
            assert_ne!(
                resolved.$($field).+,
                base.$($field).+,
                "the file's {} is its base's",
                stringify!($($field).+)
            );
        };
    }
    differs_from_base!(typography.composition_underline);
    differs_from_base!(typography.mnemonic_underline);
    let rest = crate::query::ButtonQuery::new(WidgetState::NONE);
    assert_eq!(resolved.button.body(rest).stroke_inset, Some(0.25));
    assert_ne!(
        resolved.button.body(rest).stroke_inset,
        base.button.body(rest).stroke_inset
    );
    differs_from_base!(colors.spelling_error);
    differs_from_base!(layout.scroll_edge_fade);
    differs_from_base!(layout.scroll_chaining);
    differs_from_base!(layout.overscroll);
    differs_from_base!(marks.check);
    differs_from_base!(marks.mixed);
    differs_from_base!(timings.tooltip_reshow_delay_ms);
    differs_from_base!(timings.tooltip_linger_ms);
    differs_from_base!(timings.menu_hover_close_ms);
    differs_from_base!(timings.spin_repeat_delay_ms);
    differs_from_base!(timings.spin_repeat_interval_ms);
    differs_from_base!(button.even_label_box);
    differs_from_base!(input.wheel_steps);
    differs_from_base!(list.grid_color_disabled);
    differs_from_base!(combo_box.list_enter_reaches_parent);
    differs_from_base!(combo_box.text_end_room);
    differs_from_base!(combo_box.edit_arrow_inset);
    differs_from_base!(combo_box.arrow_inset);
    differs_from_base!(combo_box.edit_height);
    differs_from_base!(timings.tooltip_hide_per_char);
    differs_from_base!(input.step_buttons);
    differs_from_base!(input.text_box_height);
    differs_from_base!(slider.tick_length_above_only);
    differs_from_base!(dialog.entrance_distance);
    differs_from_base!(dialog.entrance_transition);
    differs_from_base!(dialog.button_icons);
    differs_from_base!(dialog.button_align);
    differs_from_base!(dialog.button_roles);
    differs_from_base!(dialog.default_button);
    differs_from_base!(dialog.header_padding);
    differs_from_base!(dialog.footer_padding);
    differs_from_base!(dialog.area_line);
    differs_from_base!(dialog.close_button);
    differs_from_base!(dialog.header_footer_from_outer_edge);
    differs_from_base!(dialog.exit_transition);
    differs_from_base!(dialog.window_margin);
    differs_from_base!(dialog.width_from_content);
    differs_from_base!(menu.exit_transition);
    differs_from_base!(tooltip.exit_transition);
    differs_from_base!(popover.exit_transition);
    differs_from_base!(combo_box.list_exit_transition);
    differs_from_base!(spinner.fade);
    differs_from_base!(calendar.holiday);
    differs_from_base!(calendar.title.color);
    differs_from_base!(calendar.cell_min_height);
    differs_from_base!(calendar.cell_extra_width);
    differs_from_base!(calendar.highlight_margin);
    differs_from_base!(calendar.refused_day_fill);
    differs_from_base!(calendar.refused_day_hover_fill);
    differs_from_base!(calendar.year_popup.fill);
    differs_from_base!(calendar.year_popup.padding);
    differs_from_base!(calendar.popup.fill);
    differs_from_base!(calendar.year_bevel);
    differs_from_base!(calendar.year_field_chars);
    differs_from_base!(progress_bar.label_gap);
    differs_from_base!(progress_bar.label_end_inset);
    assert_ne!(
        resolved.checkbox.container(WidgetState::NONE).padding,
        base.checkbox.container(WidgetState::NONE).padding
    );
    assert_ne!(
        resolved.radio.container(WidgetState::NONE).padding,
        base.radio.container(WidgetState::NONE).padding
    );
    differs_from_base!(menu.check_style);
    differs_from_base!(menu.check_column);
    differs_from_base!(menu.submenu_offset);
    differs_from_base!(menu.section_label.color);
    differs_from_base!(menu.section);
    differs_from_base!(menu.arrow_column);
    differs_from_base!(menu.label_inset);
    differs_from_base!(list.grid_shown);
    differs_from_base!(list.alternate_rows);
    differs_from_base!(list.ascending_arrow_up);
    differs_from_base!(list.icon_inset);
    differs_from_base!(list.icon_text_gap);
    differs_from_base!(list.icon_size);
    differs_from_base!(list.icon_room);
    differs_from_base!(list.sort_arrow_gap);
    differs_from_base!(sidebar.width);
    differs_from_base!(sidebar.icon_inset);
    differs_from_base!(sidebar.icon_text_gap);
    differs_from_base!(sidebar.icon_room);
    differs_from_base!(list.header_align);
    differs_from_base!(list.grid_line_after_last_column);
    differs_from_base!(list.rows_end_at_last_column);
    differs_from_base!(list.selected_edge_fills);
    differs_from_base!(combo_box.swatch);
    differs_from_base!(toolbar.button_focus);
    differs_from_base!(toolbar.button_label_spaces);
    differs_from_base!(combo_box.row_padding);
    differs_from_base!(combo_box.first_row_padding);
    differs_from_base!(combo_box.max_rows);
    differs_from_base!(segmented_control.segment_gap);
    differs_from_base!(segmented_control.segment_at_least_square);
    differs_from_base!(tooltip.glides);
    differs_from_base!(spinner.kind);
    differs_from_base!(spinner.room);
    differs_from_base!(spinner.icon_sizes);
    differs_from_base!(spinner.disabled_color);
    differs_from_base!(progress_bar.indeterminate_stripes);
    differs_from_base!(group_box.title_align);
    differs_from_base!(group_box.title_padding);
    differs_from_base!(message.icon_text_gap);
    differs_from_base!(message.fill_corners);
    differs_from_base!(breadcrumb.arrow_room);
    assert_ne!(
        resolved.checkbox.indicator(WidgetState::NONE).fades,
        base.checkbox.indicator(WidgetState::NONE).fades
    );
    assert_ne!(
        base.toolbar
            .button_icon(WidgetState::FOCUSED)
            .rendering_mode,
        IconRenderingMode::Lightened
    );
    assert_ne!(
        selected.centre_baseline,
        base.breadcrumb
            .item_label(WidgetState::SELECTED)
            .centre_baseline
    );
    assert_ne!(
        resolved.message.container(warning).fill,
        base.message.container(warning).fill
    );
    let list = StyleQuery::new(WidgetState::NONE);
    assert_ne!(
        resolved.combo_box.list(list).padding,
        base.combo_box.list(list).padding
    );
    let hovered = StyleQuery::new(WidgetState::HOVER);
    assert_eq!(resolved.combo_box.item(hovered).fill, Paint::Solid(GREEN));
    assert_ne!(
        resolved.combo_box.item(hovered).fill,
        base.combo_box.item(hovered).fill
    );

    let sections = NEW_KEYS
        .split_once("[typography]")
        .map(|(_, rest)| format!("[typography]{rest}"))
        .ok_or("no [typography]")?;
    let patch = ThemePatch::from_toml(&sections)?;
    let text = toml::to_string(&patch)?;
    assert_eq!(ThemePatch::from_toml(&text)?, patch, "{text}");
    let json = serde_json::to_string(&patch)?;
    assert_eq!(serde_json::from_str::<ThemePatch>(&json)?, patch, "{json}");
    Ok(())
}

/// A dialog's placement, its one variant, read onto a base that leaves it
/// unstated.
#[test]
fn a_dialog_s_placement_reads_and_applies() -> TestResult {
    const PLACEMENT: &str =
        "name = \"placement\"\nbase = \"ios-13\"\n\n[widgets.dialog]\nplacement = \"centered\"\n";
    assert_eq!(
        Theme::preset(Preset::Ios13)
            .resolve_current()
            .dialog
            .placement,
        None
    );
    let resolved = Theme::from_toml(PLACEMENT)?.resolve_current();
    assert_eq!(resolved.dialog.placement, Some(DialogPlacement::Centered));
    let patch = ThemePatch::from_toml("[widgets.dialog]\nplacement = \"centered\"\n")?;
    let text = toml::to_string(&patch)?;
    assert_eq!(ThemePatch::from_toml(&text)?, patch, "{text}");
    Ok(())
}

/// A dialog with no default button, read onto a base that leaves it
/// unstated; an unknown role is refused.
#[test]
fn a_dialog_without_a_default_button_reads_and_applies() -> TestResult {
    const NONE: &str = "name = \"no default\"\nbase = \"adwaita\"\n\n[widgets.dialog]\ndefault_button = \"none\"\n";
    assert_eq!(
        Theme::preset(Preset::Adwaita)
            .resolve_current()
            .dialog
            .default_button,
        None
    );
    let resolved = Theme::from_toml(NONE)?.resolve_current();
    assert_eq!(
        resolved.dialog.default_button,
        Some(DialogDefaultButton::None)
    );
    let patch = ThemePatch::from_toml("[widgets.dialog]\ndefault_button = \"none\"\n")?;
    let text = toml::to_string(&patch)?;
    assert_eq!(ThemePatch::from_toml(&text)?, patch, "{text}");
    assert!(
        ThemePatch::from_toml("[widgets.dialog]\ndefault_button = { role = \"ok\" }\n").is_err()
    );
    Ok(())
}

#[test]
fn the_new_keys_are_checked() -> TestResult {
    for (text, path) in [
        (
            "[typography]\ncomposition_underline = { kind = \"underline\", thickness = -1.0 }",
            "typography.composition_underline.thickness",
        ),
        (
            "[colors]\nspelling_error = \"srgb(1.0, 0.0, 0.0, 2.0)\"",
            "line 2, column 18",
        ),
        (
            "[widgets.sidebar]\nwidth = { fixed = -1.0 }",
            "widgets.sidebar.width.fixed",
        ),
        (
            "[widgets.sidebar]\nwidth = { fraction = { of_window = 0.0, min = 1.0 } }",
            "widgets.sidebar.width.fraction.of_window",
        ),
        (
            "[widgets.sidebar]\nwidth = { fraction = { of_window = 1.5, min = 1.0 } }",
            "widgets.sidebar.width.fraction.of_window",
        ),
        (
            "[widgets.sidebar]\nwidth = { fraction = { of_window = 0.5, min = -1.0 } }",
            "widgets.sidebar.width.fraction.min",
        ),
        (
            "[widgets.sidebar]\n\
             width = { fraction = { of_window = 0.5, min = 9.0, max = 8.0 } }",
            "widgets.sidebar.width.fraction.max",
        ),
        (
            "[widgets.sidebar]\nicon_inset = -1.0",
            "widgets.sidebar.icon_inset",
        ),
        (
            "[marks]\nmixed = { boxes = [[0.0, 0.0, -0.5, 0.1]], corner_radius = 0.0 }",
            "marks.mixed.boxes[0][2]",
        ),
        (
            "[marks]\ncheck = { lines = [[[0.0, 0.0], [0.5, nan]]], round = true }",
            "marks.check.lines[0][1][1]",
        ),
        (
            "[widgets.dialog]\nheader_padding = { top = -1.0, right = 0.0, bottom = 0.0, left = 0.0 }",
            "widgets.dialog.header_padding.top",
        ),
        (
            "[widgets.group_box]\ntitle_padding = { top = 0.0, right = 0.0, bottom = -1.0, left = -1.0 }",
            "widgets.group_box.title_padding.left",
        ),
        (
            "[widgets.breadcrumb]\narrow_room = -16.0",
            "widgets.breadcrumb.arrow_room",
        ),
        (
            "[[widgets.checkbox.rules]]\ncontainer.padding = { top = 2.0, right = 0.0, bottom = -2.0, left = 2.0 }",
            "widgets.checkbox.rules[0].container.padding.bottom",
        ),
        (
            "[[widgets.checkbox.rules]]\nindicator.fades = [{ flags = [\"hover\"], unless = [\"hover\"], properties = [\"stroke\"], drawn = \"both\", transition = { duration_ms = 100, delay_ms = 0, timing = \"linear\" } }]",
            "widgets.checkbox.rules[0].indicator.fades[0].flags",
        ),
        (
            "[[widgets.checkbox.rules]]\nindicator.fades = [{ flags = [\"hover\"], unless = [], properties = [], drawn = \"both\", transition = { duration_ms = 100, delay_ms = 0, timing = \"linear\" } }]",
            "widgets.checkbox.rules[0].indicator.fades[0].properties",
        ),
        (
            "[[widgets.checkbox.rules]]\nstates = [\"hover\"]\nindicator.fades = [{ flags = [\"hover\"], unless = [], properties = [\"stroke\"], drawn = \"both\", transition = { duration_ms = 100, delay_ms = 0, timing = \"linear\" } }]",
            "widgets.checkbox.rules[0].indicator.fades",
        ),
        (
            "[[widgets.checkbox.rules]]\nindicator.fades = [{ flags = [\"hover\"], unless = [], properties = [\"stroke\"], drawn = \"both\", transition = { duration_ms = 100, delay_ms = 0, timing = { cubic_bezier = [0.25, nan, 0.25, 1.0] } } }]",
            "widgets.checkbox.rules[0].indicator.fades[0].transition.timing",
        ),
        (
            "[[widgets.checkbox.rules]]\nindicator.fades = [{ flags = [\"hover\"], unless = [], properties = [\"stroke\", \"cursor\"], drawn = \"both\", transition = { duration_ms = 100, delay_ms = 0, timing = \"linear\" } }]",
            "widgets.checkbox.rules[0].indicator.fades[0].properties",
        ),
        (
            "[[widgets.breadcrumb.rules]]\nitem_label.centre_baseline = nan",
            "widgets.breadcrumb.rules[0].item_label.centre_baseline",
        ),
        (
            "[[widgets.breadcrumb.rules]]\nitem_label.line_gap = nan",
            "widgets.breadcrumb.rules[0].item_label.line_gap",
        ),
        (
            "[widgets.calendar]\nhighlight_margin = { top = 1.0, right = -2.0, bottom = 1.0, left = 2.0 }",
            "widgets.calendar.highlight_margin.right",
        ),
        (
            "[widgets.calendar]\nyear_bevel = { light = \"#ff0000\", mid = \"#00ff00\", dark = \"#0000ff\", line_width = 0.0, mid_width = 2.0 }",
            "widgets.calendar.year_bevel.line_width",
        ),
        (
            "[widgets.calendar]\nyear_bevel = { light = \"#ff0000\", mid = \"#00ff00\", dark = \"#0000ff\", line_width = 1.0, mid_width = -2.0 }",
            "widgets.calendar.year_bevel.mid_width",
        ),
        (
            "[widgets.calendar]\nyear_field_chars = 0.0",
            "widgets.calendar.year_field_chars",
        ),
        (
            "[widgets.calendar]\nyear_popup.padding = { top = 5.0, right = 6.0, bottom = -5.0, left = 6.0 }",
            "widgets.calendar.year_popup.padding.bottom",
        ),
        (
            "[widgets.dialog]\nwindow_margin = -8.0",
            "widgets.dialog.window_margin",
        ),
        (
            "[widgets.menu]\nsection = { padding = { top = 0.0, right = 0.0, bottom = 0.0, left = 0.0 }, min_height = 28.0, gap = -6.0 }",
            "widgets.menu.section.gap",
        ),
        (
            "[widgets.menu]\nsection = { padding = { top = 0.0, right = -1.0, bottom = 0.0, left = 0.0 }, min_height = 28.0, gap = 6.0 }",
            "widgets.menu.section.padding.right",
        ),
        (
            "[widgets.menu]\narrow_column = [4.0, -20.0]",
            "widgets.menu.arrow_column[1]",
        ),
        (
            "[widgets.menu]\ncheck_column = [20.0, -4.0]",
            "widgets.menu.check_column[1]",
        ),
        (
            "[widgets.input]\nstep_buttons = { column = { inset = -2.0, width = 20.0, height = 20.0 } }",
            "widgets.input.step_buttons.column.inset",
        ),
        (
            "[widgets.input]\nstep_buttons = { column = { inset = 2.0, width = 20.0, height = -20.0 } }",
            "widgets.input.step_buttons.column.height",
        ),
        (
            "[widgets.input]\nstep_buttons = { row = { inset = 0.0, button_width = -33.0, button_height = 34.0 } }",
            "widgets.input.step_buttons.row.button_width",
        ),
        (
            "[widgets.input]\ntext_box_height = -18.0",
            "widgets.input.text_box_height",
        ),
        (
            "[widgets.spinner]\nicon_sizes = [16.0, 22.0, 22.0]",
            "widgets.spinner.icon_sizes[2]",
        ),
        (
            "[widgets.spinner]\nicon_sizes = [16.0, -22.0]",
            "widgets.spinner.icon_sizes[1]",
        ),
        (
            "[widgets.list]\nselected_edge_fills = [{ scale = 0.0, edge = \"top\", cover = 0.75, \
             focused = \"#ff0000\", unfocused = \"#00ff00\" }]",
            "widgets.list.selected_edge_fills[0].scale",
        ),
        (
            "[widgets.list]\nselected_edge_fills = [{ scale = 0.75, edge = \"top\", cover = 0.4, \
             focused = \"#ff0000\", unfocused = \"#00ff00\" }]",
            "widgets.list.selected_edge_fills[0].cover",
        ),
        (
            "[widgets.list]\nselected_edge_fills = [{ scale = 0.75, edge = \"top\", cover = nan, \
             focused = \"#ff0000\", unfocused = \"#00ff00\" }]",
            "widgets.list.selected_edge_fills[0].cover",
        ),
        (
            "[widgets.list]\nselected_edge_fills = [{ scale = 0.75, edge = \"top\", cover = 1.0, \
             focused = \"#ff0000\", unfocused = \"#00ff00\" }]",
            "widgets.list.selected_edge_fills[0].cover",
        ),
        (
            "[widgets.list]\nselected_edge_fills = [{ scale = 0.75, edge = \"bottom\", cover = \
             0.75, focused = \"#ff0000\", unfocused = \"#00ff00\" }, { scale = 0.75, edge = \
             \"bottom\", cover = 0.751, focused = \"#ff0000\", unfocused = \"#00ff00\" }]",
            "widgets.list.selected_edge_fills[1].cover",
        ),
        (
            "[widgets.dialog]\nbutton_roles = [\"help\", \"accept\", \"reject\", \"accept\"]",
            "widgets.dialog.button_roles[3]",
        ),
        (
            "[widgets.slider]\ntick_length_above_only = -8.0",
            "widgets.slider.tick_length_above_only",
        ),
        (
            "[widgets.menu]\nsubmenu_offset = [inf, 0.0]",
            "widgets.menu.submenu_offset[0]",
        ),
        (
            "[widgets.progress_bar]\nindeterminate_stripes = { width = 0.0, color = \"#ff0000\" }",
            "widgets.progress_bar.indeterminate_stripes.width",
        ),
        (
            "[widgets.combo_box]\nmax_rows = 0",
            "widgets.combo_box.max_rows",
        ),
        (
            "[widgets.combo_box]\ntext_end_room = -30.0",
            "widgets.combo_box.text_end_room",
        ),
        (
            "[widgets.toolbar]\nbutton_label_spaces = -2.0",
            "widgets.toolbar.button_label_spaces",
        ),
        (
            "[widgets.toolbar]\nimage_button_width = -36.0",
            "widgets.toolbar.image_button_width",
        ),
        (
            "[widgets.combo_box]\nedit_arrow_inset = -2.0",
            "widgets.combo_box.edit_arrow_inset",
        ),
        (
            "[widgets.combo_box]\narrow_inset = -1.0",
            "widgets.combo_box.arrow_inset",
        ),
        (
            "[widgets.combo_box]\nedit_height = -32.0",
            "widgets.combo_box.edit_height",
        ),
        (
            "[widgets.menu]\nsection_label.letter_spacing = nan",
            "widgets.menu.section_label.letter_spacing",
        ),
        (
            "[[widgets.combo_box.rules]]\nfield.padding = { top = -1.0, right = 0.0, bottom = 0.0, left = 0.0 }",
            "widgets.combo_box.rules[0].field.padding.top",
        ),
        (
            "[[widgets.combo_box.rules]]\nlist.padding = { top = nan, right = 0.0, bottom = 0.0, left = 0.0 }",
            "widgets.combo_box.rules[0].list.padding.top",
        ),
        (
            "[widgets.progress_bar]\nindeterminate_stripes = { width = -10.0, color = \"#ff0000\" }",
            "widgets.progress_bar.indeterminate_stripes.width",
        ),
    ] {
        assert_eq!(invalid(ThemePatch::from_toml(text))?, path, "{text}");
    }
    Ok(())
}

/// A key the new sections do not have, and a value of the wrong form, are
/// refused where the TOML parser finds them.
#[test]
fn the_new_sections_refuse_what_they_do_not_hold() -> TestResult {
    for text in [
        "[timings]\ntooltip_show_ms = 500",
        "[timings]\ntooltip_linger_ms = -1",
        "[timings]\nspin_repeat_delay_ms = -500",
        "[widgets.calendar]\nyear_bevel = { light = \"#ff0000\", mid = \"#00ff00\", line_width = 1.0, mid_width = 2.0 }",
        "[timings]\ntooltip_reshow_delay_ms = 20.5",
        "[marks]\ncheck = { lines = [[[0.0, 0.0], [1.0, 1.0]]], round = true, width = 2.0 }",
        "[marks]\ncheck = { lines = [[[0.0, 0.0], [1.0, 1.0]]] }",
        "[marks]\nmixed = { boxes = [[0.0, 0.0, 1.0, 1.0]] }",
        "[[widgets.checkbox.rules]]\ncontainer.gap = 4.0",
        "[[widgets.radio.rules]]\ncontainer.label_gap = 4.0",
        "[widgets.calendar]\ncell_height = 24.0",
        "[widgets.dialog]\nexit_transition = { duration_ms = 200, timing = \"quart_out\" }",
    ] {
        let path = invalid(ThemePatch::from_toml(text))?;
        assert!(path.starts_with("line 2, column "), "{text}: {path}");
    }
    Ok(())
}

/// `status_bar.item_gap` is read from a theme file over a base that states none (windows-11; adwaita
/// states 4, GN-76), and a file stating the bar's fill alone states none.
#[test]
fn a_theme_file_states_the_status_bar_item_gap() -> TestResult {
    let file = |key: &str| {
        format!("name = \"stated\"\nbase = \"windows-11\"\n\n[widgets.status_bar]\n{key}\n")
    };
    let gap = |key: &str| -> Result<Option<f32>, Box<dyn std::error::Error>> {
        Ok(Theme::from_toml(&file(key))?
            .resolve_current()
            .status_bar
            .item_gap)
    };
    assert_eq!(gap("item_gap = 6.0")?, Some(6.0));
    let base = Theme::preset(Preset::Windows11).resolve_current();
    assert_eq!(base.status_bar.item_gap, None);
    assert_eq!(gap("bar = { fill = \"#ff0000\" }")?, None);
    Ok(())
}

a_theme_file_states! {
    /// `menu_bar.menu_offset`; the titles' gap alone states none.
    a_theme_file_states_the_menu_bar_menu_offset:
    menu_bar.menu_offset = [1.0, -2.0];
    "widgets.menu_bar", "menu_offset = [1.0, -2.0]"; "item_gap = 3.0"
}

a_theme_file_states! {
    /// `menu.shortcut_gap`; the label inset alone states none.
    a_theme_file_states_the_menu_shortcut_gap:
    menu.shortcut_gap = 4.0;
    "widgets.menu", "shortcut_gap = 4.0"; "label_inset = 4.0"
}

a_theme_file_states! {
    /// `list.grid_width`; the grid shown alone states none.
    a_theme_file_states_the_list_grid_width:
    list.grid_width = 1.0;
    "widgets.list", "grid_width = 1.0"; "grid_shown = true"
}

/// `tab.layout` is read from a theme file over a base that states none (windows-11; adwaita
/// states GTK's notebook, GN-77), both variants by name, and a file stating the tabs' gap alone
/// states none.
#[test]
fn a_theme_file_states_the_tab_layout() -> TestResult {
    use crate::widgets::TabLayout;
    let layout = |key: &str| -> Result<Option<TabLayout>, Box<dyn std::error::Error>> {
        let file = format!("name = \"stated\"\nbase = \"windows-11\"\n\n[widgets.tab]\n{key}\n");
        Ok(Theme::from_toml(&file)?.resolve_current().tab.layout)
    };
    assert_eq!(layout("layout = \"q_tab_bar\"")?, Some(TabLayout::QTabBar));
    assert_eq!(
        layout("layout = \"gtk_notebook\"")?,
        Some(TabLayout::GtkNotebook)
    );
    let base = Theme::preset(Preset::Windows11).resolve_current();
    assert_eq!(base.tab.layout, None);
    assert_eq!(layout("item_gap = 2.0")?, None);
    Ok(())
}

a_theme_file_states! {
    /// `toolbar.layout`; the items' gap alone states none.
    a_theme_file_states_the_toolbar_layout:
    toolbar.layout = crate::widgets::ToolbarLayout::QToolBar;
    "widgets.toolbar", "layout = \"q_tool_bar\""; "item_gap = 2.0"
}

a_theme_file_states! {
    /// `toolbar.menu_arrow_room`; the layout alone states none.
    a_theme_file_states_the_toolbar_menu_arrow_room:
    toolbar.menu_arrow_room = 20.0;
    "widgets.toolbar", "menu_arrow_room = 20.0"; "layout = \"q_tool_bar\""
}

a_theme_file_states! {
    /// `toolbar.image_button_width`; the arrow's room alone states none.
    a_theme_file_states_the_toolbar_image_button_width:
    toolbar.image_button_width = 36.0;
    "widgets.toolbar", "image_button_width = 36.0"; "menu_arrow_room = 20.0"
}

/// `toolbar.text_button_as_push_button` in a theme file on kde-breeze, which states none; the
/// arrow's room alone states none.
#[test]
fn a_theme_file_states_the_toolbar_text_button_as_push_button() -> TestResult {
    let file = |key: &str| {
        format!("name = \"stated\"\nbase = \"kde-breeze\"\n\n[widgets.toolbar]\n{key}\n")
    };
    let stated = Theme::from_toml(&file("text_button_as_push_button = true"))?.resolve_current();
    assert_eq!(stated.toolbar.text_button_as_push_button, Some(true));
    let base = Theme::preset(Preset::KdeBreeze).resolve_current();
    assert_eq!(base.toolbar.text_button_as_push_button, None);
    let other = Theme::from_toml(&file("menu_arrow_room = 20.0"))?.resolve_current();
    assert_eq!(other.toolbar.text_button_as_push_button, None);
    Ok(())
}

a_theme_file_states! {
    /// `input.password_mask`; the reveal time alone states none.
    a_theme_file_states_the_input_password_mask:
    input.password_mask = '\u{25cf}';
    "widgets.input", "password_mask = \"\u{25cf}\""; "password_reveal_ms = 0"
}

a_theme_file_states! {
    /// `input.password_reveal_ms`; the mask alone states none.
    a_theme_file_states_the_input_password_reveal_ms:
    input.password_reveal_ms = 0;
    "widgets.input", "password_reveal_ms = 0"; "password_mask = \"\u{25cf}\""
}

a_theme_file_states! {
    /// `dialog.title_close_gap`; the title placement alone states none.
    a_theme_file_states_the_dialog_title_close_gap:
    dialog.title_close_gap = 4.0;
    "widgets.dialog", "title_close_gap = 4.0"; "title_placement = \"rounded_half_up\""
}

a_theme_file_states! {
    /// `dialog.button_row_stacks`; the title's gap alone states none.
    a_theme_file_states_the_dialog_button_row_stacks:
    dialog.button_row_stacks = true;
    "widgets.dialog", "button_row_stacks = true"; "title_close_gap = 4.0"
}

a_theme_file_states! {
    /// `menu.trailing_padding_without_shortcuts`; the shortcut gap alone states none.
    a_theme_file_states_the_menu_trailing_padding_without_shortcuts:
    menu.trailing_padding_without_shortcuts = 15.0;
    "widgets.menu", "trailing_padding_without_shortcuts = 15.0"; "shortcut_gap = 4.0"
}

a_theme_file_states! {
    /// `menu.width_columns`; the trailing room alone states none.
    a_theme_file_states_the_menu_width_columns:
    menu.width_columns = [22.0, 22.0];
    "widgets.menu", "width_columns = [22.0, 22.0]"; "trailing_padding_without_shortcuts = 14.0"
}

a_theme_file_states! {
    /// `calendar.popup_date_actions`; the table placement alone states none.
    a_theme_file_states_the_calendar_popup_date_actions:
    calendar.popup_date_actions = true;
    "widgets.calendar", "popup_date_actions = true"; "table_placement = \"k_date_table\""
}

a_theme_file_states! {
    /// `segmented_control.wraps`; square segments alone state none.
    a_theme_file_states_the_segmented_control_wraps:
    segmented_control.wraps = false;
    "widgets.segmented_control", "wraps = false"; "segment_at_least_square = true"
}

a_theme_file_states! {
    /// `switch.thumb_inset`; the label gap alone states none.
    a_theme_file_states_the_switch_thumb_inset:
    switch.thumb_inset = 2.0;
    "widgets.switch", "thumb_inset = 2.0"; "label_gap = 4.0"
}
