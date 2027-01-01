//! What the Feedback page's widgets report about themselves (showcase-app spec §3.4).

use std::time::Duration;

use gpui::{Pixels, px, transparent_white};
use gpui_base::TooltipDefaults;
use gpui_component::{Colorize as _, Size, theme::Theme};
use native_theme::{ResolvedTheme as NtTheme, WidgetState};
#[cfg(feature = "widgets")]
use native_theme_gpui::widgets::{ProgressBarLook, SpinnerLook};
use native_theme_gpui::{fill_of, text_color_of};

use super::{
    ColorClaim, WidgetInfo, claim, edge_claim, px_text, stated, stated_claim, stroke_color_of,
    stroke_width_of,
};
use crate::demo::{
    ButtonKind, CircleKind, MarkerKind, Severity, ShimmerKind, SpinnerKind, TagKind,
};
use crate::support::SampleIcon;

/// An `Alert` of `severity` at the default Size, a `banner` or not. The
/// caller adds what the Alert says.
pub fn alert(t: &Theme, severity: Severity, banner: bool) -> WidgetInfo {
    // (text and icon, fill, edge), each read in its variant's arm of
    // AlertVariant. The fill and the edge are the variant's colour mixed
    // toward transparent white in Oklab -- `mix_oklab`'s factor is the first
    // colour's share (theme/color.rs:45-50) -- so the swatches are the mixes.
    let (text, fill, edge) = match severity {
        Severity::Info => (
            claim(
                "text and icon",
                "info",
                t.info,
                "gpui-component/alert.rs:32",
            ),
            claim(
                "bg, info at 4%",
                "info",
                t.info.mix_oklab(transparent_white(), 0.04),
                "gpui-component/alert.rs:42",
            ),
            claim(
                "border, info at 30%",
                "info",
                t.info.mix_oklab(transparent_white(), 0.3),
                "gpui-component/alert.rs:52",
            ),
        ),
        Severity::Success => (
            claim(
                "text and icon",
                "success",
                t.success,
                "gpui-component/alert.rs:33",
            ),
            claim(
                "bg, success at 4%",
                "success",
                t.success.mix_oklab(transparent_white(), 0.04),
                "gpui-component/alert.rs:43",
            ),
            claim(
                "border, success at 30%",
                "success",
                t.success.mix_oklab(transparent_white(), 0.3),
                "gpui-component/alert.rs:53",
            ),
        ),
        Severity::Warning => (
            claim(
                "text and icon",
                "warning",
                t.warning,
                "gpui-component/alert.rs:34",
            ),
            claim(
                "bg, warning at 4%",
                "warning",
                t.warning.mix_oklab(transparent_white(), 0.04),
                "gpui-component/alert.rs:44",
            ),
            claim(
                "border, warning at 30%",
                "warning",
                t.warning.mix_oklab(transparent_white(), 0.3),
                "gpui-component/alert.rs:54",
            ),
        ),
        Severity::Error => (
            claim(
                "text and icon",
                "danger",
                t.danger,
                "gpui-component/alert.rs:35",
            ),
            claim(
                "bg, danger at 4%",
                "danger",
                t.danger.mix_oklab(transparent_white(), 0.04),
                "gpui-component/alert.rs:45",
            ),
            claim(
                "border, danger at 30%",
                "danger",
                t.danger.mix_oklab(transparent_white(), 0.3),
                "gpui-component/alert.rs:55",
            ),
        ),
    };
    let name = severity.name();
    let info = WidgetInfo::new("Alert").color(text).color(fill).color(edge);
    let info = if banner {
        info.variant(format!("{name}, banner")).not_themeable(
            "banner",
            "full width, with no corner radius and no title (alert.rs, banner)",
        )
    } else {
        info.variant(name)
            .config("border-radius", format!("radius: {}px", t.radius.as_f32()))
    };
    info.not_themeable("tints", "the variant colour mixed toward transparent white in Oklab: 4% of it for the fill and 30% for the edge -- one token at three strengths, the swatches showing what is painted (alert.rs, AlertVariant)")
        .not_themeable("padding", "px literals per Size, but reachable: Alert is Styled and applies the caller's refinement after its own paddings (alert.rs, Alert::render). Its corner radius already comes from the theme (alert.rs, Alert::render radius). No builder refines it: a theme's message has an icon and a text of its own, which an Alert's refinement does not reach, so where a theme states a message, widgets::Message draws it (native-theme-gpui/widgets/message.rs, Message)")
        .not_themeable("icon", format!("the {name} variant's default, not a fixed glyph: Alert::icon replaces it with any Icon (alert.rs, Alert::icon), and an Icon takes a path or raw SVG bytes (icon.rs, Icon::path, Icon::data), so a platform icon from this connector's loader can be handed to it"))
        .not_themeable("icon size", "the Alert's text size: an Icon given no size takes the font size it inherits (icon.rs, Icon::into_svg), and the Alert sets text_sm (alert.rs, Alert::render) -- a rem, so it follows the platform font; message.icon's size is widgets::Message's")
}

/// One of the Feedback page's Alerts, of `severity`, at the default Size,
/// with the icon upstream gives that severity, and upstream's close button
/// where `closable`. The caller adds what the Alert says.
pub fn severity_alert(t: &Theme, severity: Severity, closable: bool) -> WidgetInfo {
    let icon = format!(
        "its severity's icon, {} ({})",
        severity.upstream_icon(),
        match severity {
            Severity::Info => "alert.rs, Alert::info",
            Severity::Success => "alert.rs, Alert::success",
            Severity::Warning => "alert.rs, Alert::warning",
            Severity::Error => "alert.rs, Alert::error",
        }
    );
    let info = alert(t, severity, false);
    if !closable {
        return info.not_themeable("own icons", super::own_icons(&icon));
    }
    info.color(claim(
        "close button at rest",
        "transparent",
        t.transparent,
        "gpui-component/button/button.rs:1138",
    ))
    .colors(
        super::chrome::ghost_colours(t, super::chrome::GhostContent::Icon)
            .into_iter()
            .map(|c| ColorClaim {
                role: close_button_role(c.role),
                ..c
            }),
    )
    .not_themeable("close button", "after the message, a ghost, extra small Button named Close, a Tab stop: gpui-component's own, which the theme reaches through the ghost variant's tokens alone (alert.rs, Alert::render; button/button.rs, ButtonVariant::bg_color, text_color, hovered and active)")
    .instance("close", "a click on the close button hides the Alert until the Feedback page is shown again (alert.rs, Alert::on_close)")
    .not_themeable("own icons", super::own_icons(&format!("{icon}, and Close on its close button (alert.rs, Alert::render)")))
}

/// The role of a Ghost Button's colour (`chrome::ghost_colours`, an icon's)
/// on an Alert's close button: named for the button, as the Alert's own
/// colours are named for the Alert.
fn close_button_role(role: &'static str) -> &'static str {
    match role {
        "icon" => "close button icon",
        "icon on hover" => "close button icon on hover",
        "hover" => "close button hover",
        "hover, at 50% (dark mode)" => "close button hover, at 50% (dark mode)",
        "pressed" => "close button pressed",
        other => other,
    }
}

/// A `Progress` bar at `value` percent, or loading where `value` is `None`,
/// labelled `label` beside it, drawn while gpui's `reduce_motion` is as
/// given.
pub fn progress(t: &Theme, label: &str, value: Option<f32>, reduce_motion: bool) -> WidgetInfo {
    let info = WidgetInfo::new("Progress")
        .color(claim(
            "bar",
            "progress_bar",
            t.progress_bar,
            "gpui-component/progress/progress.rs:100",
        ))
        .color(claim(
            "track, progress_bar at 20% (progress/progress.rs:151)",
            "progress_bar",
            t.progress_bar.opacity(0.2),
            "gpui-component/progress/progress.rs:100",
        ))
        .not_themeable("animation", "not hardcoded upstream: the fill transitions over the theme's duration_normal and easing_move (progress/progress.rs, Progress). native_theme_gpui::apply writes the duration from the theme's motion_tokens.standard where stated; the curve is gpui-component's, which has one curve for every move where the theme states one for each part");
    let Some(value) = value else {
        return loading(
            info,
            reduce_motion,
            "progress/progress.rs, Progress::render",
        )
        .instance("label", label.to_string());
    };
    let info = if reduce_motion {
        info.instance("reduced motion", "on, so a change of value jumps to it, unanimated (gpui-base/motion.rs, transition_with_status)")
    } else {
        info
    };
    info.instance("value", format!("{value}%"))
        .instance("label", label.to_string())
}

/// A loading bar's motion, `source` the upstream code that runs it: the
/// sweep, or under reduced motion the still fill.
fn loading(info: WidgetInfo, reduce_motion: bool, source: &str) -> WidgetInfo {
    let info = info
        .variant("loading")
        .instance("value", "none: indeterminate, so a screen reader is given no value (gpui-base/progress.rs, Progress::indeterminate)");
    if reduce_motion {
        info.instance("reduced motion", format!("on, so the fill stands still in the middle of the track, 0.325 of it in from either end ({source})"))
    } else {
        info.instance("motion", format!("the fill sweeps the track once a second, eased in and out ({source}, \"progress-loading\")"))
    }
}

/// A theme-drawn `widgets::ProgressBar` at `value`, or loading where `value`
/// is `None` (spec §2.5 of docs/archive/todo_gpui-widgets-spec.md), under the
/// installed 0.8.0 theme `r`, drawn while gpui's `reduce_motion` is as given:
/// what `ProgressBarLook::of` gives it, or gpui-component's own `t`
/// draws in its place where the theme states no value gpui can take at a
/// home the look reads.
#[cfg(feature = "widgets")]
pub fn native_progress(
    r: &NtTheme,
    t: &Theme,
    label: &str,
    value: Option<f32>,
    reduce_motion: bool,
) -> WidgetInfo {
    match ProgressBarLook::of(r) {
        // A loading bar's is the one stated for INDETERMINATE, none in any
        // bundled theme.
        Ok(look) => progress_look(r, look, label, value, reduce_motion).colors(edge_claim(
            "fill line",
            "progress_bar.fill(NONE).stroke.color",
            stroke_color_of(&r.progress_bar.fill(WidgetState::NONE)),
            value.and(stroke_width_of(&r.progress_bar.fill(WidgetState::NONE))),
            "native-theme-gpui/widgets/progress.rs:708",
        ))
        .config(
            "short fill",
            match (value, r.progress_bar.short_fill) {
                (Some(_), Some(native_theme::ProgressShortFill::BreezeCut)) => "progress_bar.short_fill BreezeCut: a fill no longer than the groove is thick is the fill as long as the groove is thick, from the bar's start, cut straight at its own length (native-theme-gpui/widgets/progress.rs, ProgressBar::render; kde-more.md K924)",
                (Some(_), _) => "the fill at its own length, whatever its length: the theme states no progress_bar.short_fill (native-theme-gpui/widgets/progress.rs, ProgressBar::render)",
                (None, _) => "none: a busy bar has no value's fill",
            },
        )
        .config(
            "least length",
            match r.progress_bar.fill(WidgetState::NONE).min_size {
                [Some(least), _] => format!("progress_bar.fill(NONE).min_size, {}px, at the value 0 and in a busy fill's rest at an end too (native-theme-gpui/widgets/progress.rs, least_length)", px_text(least)),
                [None, _] => "none: an empty bar shows no fill".to_owned(),
            },
        ),
        Err(unstated) => progress_by_upstream(t, unstated.home(), label, value, reduce_motion),
    }
}

/// The `Progress` gpui-component draws where `widgets::ProgressBar` cannot
/// draw its own, the theme stating no value gpui can take at `home`
/// (native-theme-gpui/widgets/progress.rs, `ProgressBar::fallback`).
#[cfg(feature = "widgets")]
pub(crate) fn progress_by_upstream(
    t: &Theme,
    home: &str,
    label: &str,
    value: Option<f32>,
    reduce_motion: bool,
) -> WidgetInfo {
    progress(t, label, value, reduce_motion).config(
        "drawn by",
        format!("gpui-component's own Progress, in upstream's colours and sizes: the theme states no value gpui can take at {home}, so widgets::ProgressBar draws upstream's in its place (native-theme-gpui/widgets/progress.rs, ProgressBar::fallback)"),
    )
}

/// A theme-drawn `widgets::ProgressBar` drawn from `look`, which
/// `ProgressBarLook::of` gave it: each claim names the home the look
/// reads and cites the line that spells it.
#[cfg(feature = "widgets")]
fn progress_look(
    r: &NtTheme,
    look: ProgressBarLook,
    label: &str,
    value: Option<f32>,
    reduce_motion: bool,
) -> WidgetInfo {
    let width = f32::from(look.border_width);
    let radius = px_text(f32::from(look.radius));
    let info = WidgetInfo::new("ProgressBar")
        .config("drawn by", "native_theme_gpui::widgets::ProgressBar, on gpui-base's headless Progress, every part from the theme (docs/archive/todo_gpui-widgets-spec.md)")
        .color(claim("fill", "progress_bar.fill(NONE).fill", look.fill, "native-theme-gpui/widgets/progress.rs:134"))
        .color(claim("track", "progress_bar.track(NONE).fill", look.track, "native-theme-gpui/widgets/progress.rs:133"))
        .colors(edge_claim("frame", "progress_bar.track(NONE).stroke.color", Some(look.border), Some(width), "native-theme-gpui/widgets/progress.rs:126"))
        .config("height", format!("progress_bar.track(NONE).min_size[1]: {}px, the frame inside it", px_text(f32::from(look.height))))
        .config("minimum width", format!("progress_bar.track(NONE).min_size[0]: {}px", px_text(f32::from(look.min_width))))
        .config("frame", if width > 0.0 {
            format!("progress_bar.track(NONE).stroke: {}px, radius {radius}px (progress_bar.track(NONE).corners), drawn over the track and the fill, under a fill whose line the theme states{} (native-theme-gpui widgets/progress.rs, Frames)", px_text(width), super::side_colours_text(look.border_colors))
        } else {
            format!("none: progress_bar.track(NONE).stroke is none or 0 wide; the track and the fill are still rounded by progress_bar.track(NONE).corners, {radius}px")
        })
        .not_themeable("animation", "to a new value over progress_bar.fill(NONE).transition where stated, at once where it is 0 ms long; where unstated, and for a loading bar's sweep without stated stripes, as gpui-component (progress/progress.rs, Progress)");
    let p = &r.progress_bar;
    let halted = p.indeterminate_motion.is_some() && p.indeterminate_period_ms == Some(0);
    let busy = halted || p.indeterminate_spans(std::time::Duration::ZERO).is_some();
    let info = match value {
        Some(value) => info.instance("value", format!("{value}%")),
        None if busy => info
            .variant("loading")
            .instance("value", "none: indeterminate, so a screen reader is given no value (gpui-base/progress.rs, Progress::indeterminate)")
            .instance("motion", if halted {
                "none: progress_bar.indeterminate_period_ms is 0, so the fill stands still over the whole bar (widgets/progress/busy.rs, Busy)"
            } else if reduce_motion && p.indeterminate_ignores_motion != Some(true) {
                "none: reduced motion is on, so the fill stands still over the whole bar (widgets/progress/busy.rs, Busy)"
            } else {
                "progress_bar.indeterminate_motion over progress_bar.indeterminate_period_ms, in progress_bar.fill(INDETERMINATE) (widgets/progress/busy.rs, Busy)"
            }),
        None => loading(
            info,
            reduce_motion,
            "native-theme-gpui widgets/progress.rs, after gpui-component's progress/progress.rs",
        ),
    };
    info.instance("label", label.to_string())
}

/// A theme-drawn `widgets::Spinner` (gpui-widgets spec §2.6) of `kind` under the
/// installed 0.8.0 theme `r`, drawn while gpui's `reduce_motion` is as
/// given: what `SpinnerLook::of_size` gives it, or gpui-component's own
/// `t` draws in its place where the theme states no value gpui can take at
/// a home the widget reads.
#[cfg(feature = "widgets")]
pub fn native_spinner(
    r: &NtTheme,
    t: &Theme,
    kind: SpinnerKind,
    reduce_motion: bool,
    icons: &crate::demo::SpinnerIcons,
) -> WidgetInfo {
    let look = match SpinnerLook::of_size(r, kind.size()) {
        Ok(look) => look,
        Err(unstated) => return spinner_by_upstream(t, kind, reduce_motion, unstated.home()),
    };
    if r.colors.window.foreground.is_none() {
        return spinner_by_upstream(t, kind, reduce_motion, "colors.window.foreground");
    }
    spinner_look(r, look, kind, reduce_motion, icons)
}

/// The `Spinner` gpui-component draws where `widgets::Spinner` cannot draw
/// its own, the theme stating no value gpui can take at `home`
/// (native-theme-gpui/widgets/spinner.rs, `Spinner::render`).
#[cfg(feature = "widgets")]
pub(crate) fn spinner_by_upstream(
    t: &Theme,
    kind: SpinnerKind,
    reduce_motion: bool,
    home: &str,
) -> WidgetInfo {
    spinner(t, kind, false, reduce_motion, None).config(
        "drawn by",
        format!("gpui-component's own Spinner, in upstream's colours and sizes: the theme states no value gpui can take at {home}, so widgets::Spinner draws upstream's in its place (native-theme-gpui/widgets/spinner.rs, Spinner::render)"),
    )
}

/// A theme-drawn `widgets::Spinner` of `kind` drawn from `look`, which
/// `SpinnerLook::of_size` gave it under `r`: each claim names the home
/// the widget reads and cites the line that spells it.
#[cfg(feature = "widgets")]
fn spinner_look(
    r: &NtTheme,
    look: SpinnerLook,
    kind: SpinnerKind,
    reduce_motion: bool,
    icons: &crate::demo::SpinnerIcons,
) -> WidgetInfo {
    use native_theme::icons::IconSet;
    let s = &r.spinner;
    let drawn = format!("{}px across: ", f32::from(look.diameter));
    let ratio = |ratio: &str, name: &str| {
        format!(
            "{drawn}spinner.diameter ({}px) {ratio}, gpui-component's own {name} ratio to its Medium (icon.rs, Icon::with_size), no less than spinner.min_diameter ({}px)",
            s.diameter, s.min_diameter
        )
    };
    let size = match kind {
        SpinnerKind::Small => ratio("× 0.875", "Small"),
        SpinnerKind::Medium => format!(
            "spinner.diameter: {}px across (at least spinner.min_diameter, {}px)",
            s.diameter, s.min_diameter
        ),
        SpinnerKind::Large => ratio("× 1.5", "Large"),
    };
    let info = WidgetInfo::new("Spinner")
        .variant(kind.name())
        .config("size", size);
    let info = match s.max_diameter {
        Some(max) => info.config(
            "greatest size",
            format!("spinner.max_diameter: {max}px; in a larger place it stands centred"),
        ),
        None => info,
    };
    let info = match look.room.filter(|_| s.room.is_some()) {
        Some(room) => info.config(
            "room",
            format!(
                "spinner.room: a square of {}px at Medium, what is drawn centred in it",
                f32::from(room)
            ),
        ),
        None => info,
    };
    let own = match look.kind {
        Some(native_theme::SpinnerKind::Arc) => Some((
            "spinner.kind is Arc, so an arc with round ends, as spinner.arc_motion moves it, over spinner.ring_color's ring where stated",
            format!(
                "spinner.stroke_width: {}px",
                px_text(f32::from(look.stroke))
            ),
        )),
        Some(native_theme::SpinnerKind::Spokes) if s.spokes.is_some() => Some((
            "spinner.kind is Spokes, so spinner.spokes, each at its opacity",
            "spinner.spokes' width, a part of the diameter".to_owned(),
        )),
        _ => None,
    };
    if let Some((drawn_by, stroke)) = own {
        return info
            .config("drawn by", format!("native_theme_gpui::widgets::Spinner: {drawn_by} (widgets/spinner/own.rs), on gpui-base's headless Progress"))
            .color(claim("mark", "spinner.color", look.color, "native-theme-gpui/widgets/spinner.rs:899"))
            .config("stroke", stroke)
            .config("turn", match look.period {
                Some(period) => format!("spinner.period_ms: a turn every {} ms at an even speed", px_text(period.as_secs_f32() * 1000.)),
                None => "a turn a second, gpui-component's indeterminate period: the theme states none".to_owned(),
            })
            .instance("animation", match (reduce_motion, s.ignores_motion == Some(true)) {
                (true, false) => "none: reduced motion is on, so it stands still",
                (true, true) => "it turns on under reduced motion (spinner.ignores_motion)",
                (false, _) => "it turns",
            });
    }
    if matches!(look.kind, Some(native_theme::SpinnerKind::Icon))
        && let Some(set) = icons.set
    {
        let tinted = matches!(set, IconSet::Material | IconSet::Lucide);
        let info = info
            .config("drawn by", format!("native_theme_gpui::widgets::Spinner: spinner.kind is Icon, so the {} icon set's busy icon (IconRole::StatusBusy, Breeze's process-working-symbolic; native_theme::icons::load_custom_icon_with_scheme, its colour-scheme classes in IconColors::from_theme), turned; the arc where the set has no such SVG icon", set.name()))
            .config("icon size", format!("spinner.icon_size({}px): {}px", f32::from(look.diameter), f32::from(look.icon)));
        let info = if tinted {
            info.color(claim(
                "icon",
                "spinner.color",
                look.color,
                "native-theme-gpui/widgets/spinner.rs:615",
            ))
        } else {
            info.colors(stated_claim(
                "icon",
                "colors.window.foreground",
                r.colors.window.foreground.map(stated),
                "native-theme-gpui/widgets/spinner.rs:617",
            ))
        };
        let turn = match look.period {
            Some(period) => format!(
                "spinner.period_ms: a turn every {} ms at an even speed",
                px_text(period.as_secs_f32() * 1000.)
            ),
            None => "a turn every 0.8 s with ease_in_out, gpui-component's own spinner's (spinner.rs, Spinner::new): the theme states no period".to_owned(),
        };
        return info
            .config("motion", turn)
            .not_themeable("icon pixels", "the icon theme's busy icon, turned: an SVG element is drawn as a mask in one colour, so the icon's own colours are lost")
            .instance("animation", if reduce_motion {
                "none: reduced motion is on, so the icon stands still"
            } else {
                "the icon turns"
            });
    }
    if icons.indicator {
        let set = icons.set.map_or("none", |set| set.name());
        let tinted = matches!(icons.set, Some(IconSet::Material | IconSet::Lucide));
        let info = info
            .config("drawn by", format!("native_theme_gpui::widgets::Spinner: the {set} icon set's own loading indicator (native_theme::icons::load_icon_indicator; FreedesktopLoader::load_indicator for a freedesktop theme), on gpui-base's headless Progress"));
        let info = if tinted {
            info.color(claim(
                "indicator",
                "spinner.color",
                look.color,
                "native-theme-gpui/widgets/spinner.rs:615",
            ))
        } else if icons.spins {
            // An SVG element draws the icon's alpha mask in its text colour
            // (gpui-pre 0.3.12 src/svg_renderer.rs:241-250,
            // src/window.rs:5257, :5282), the only element gpui turns.
            info.colors(stated_claim(
                "indicator",
                "colors.window.foreground",
                r.colors.window.foreground.map(stated),
                "native-theme-gpui/widgets/spinner.rs:617",
            ))
            .not_themeable("icon pixels", "the icon theme's one indicator icon, turned: gpui turns an SVG element but not an image (an image's sprite carries no transformation, gpui/scene.rs, PolychromeSprite), and an SVG element is drawn as a mask in one colour, so the icon's own colours are lost")
        } else {
            info.config("colour", "the icon theme's own colours, its frames drawn as images; a currentColor it sets no colour for is colors.window.foreground (native-theme/icons.rs, fill_current_color; native-theme-gpui widgets/spinner.rs, Spinner::render)")
        };
        return info
            .not_themeable("motion", "the indicator's own frames or turn (native-theme's AnimatedIcon); native-theme models no motion")
            .instance("animation", if reduce_motion {
                "none: reduced motion is on, so the indicator's first frame stands still"
            } else {
                "the indicator plays at its own frame duration"
            });
    }
    info.config("drawn by", "native_theme_gpui::widgets::Spinner: an arc, as the icon set has no loading indicator, on gpui-base's headless Progress")
        .color(claim("arc", "spinner.color", look.color, "native-theme-gpui/widgets/spinner.rs:899"))
        .config("stroke", format!("spinner.stroke_at({}px): {}px, spinner.stroke_width{}", f32::from(look.diameter), px_text(f32::from(look.stroke)), if s.stroke_scales == Some(true) { " grown with the diameter (spinner.stroke_scales)" } else { " at every size" }))
        .not_themeable("motion", "a 240° arc, the widest egui's Spinner draws (egui/widgets/spinner.rs:49), turning a turn a second; native-theme models no motion")
        .instance("animation", if reduce_motion {
            "none: reduced motion is on, so the arc stands still"
        } else {
            "the arc turns a turn a second"
        })
}

/// A `ProgressCircle` of `kind`, drawn while gpui's `reduce_motion` is as
/// given. `styled` is whether an indeterminate one took its size from
/// `geometry::spinner_size`, whose line is recorded where
/// `demo::progress_circle` applies it.
pub fn progress_circle(
    t: &Theme,
    kind: CircleKind,
    styled: bool,
    reduce_motion: bool,
) -> WidgetInfo {
    let info = WidgetInfo::new("ProgressCircle").variant(kind.name());
    // Under reduced motion an indeterminate circle holds its loop's start,
    // where both ends are at 0 (progress_circle.rs:200-204), and an arc of
    // no length is not painted (:113): only the track shows.
    let arc_drawn = kind != CircleKind::Indeterminate || !reduce_motion;
    let info = if arc_drawn {
        info.color(claim(
            "arc",
            "progress_bar",
            t.progress_bar,
            "gpui-component/progress/progress_circle.rs:174",
        ))
    } else {
        info
    };
    let info = info.color(claim(
        "track, progress_bar at 20% (progress/progress_circle.rs:116)",
        "progress_bar",
        t.progress_bar.opacity(0.2),
        "gpui-component/progress/progress_circle.rs:174",
    ));
    let determinate_size = "size_2 to size_5 per Size, rems, so it follows the platform font; the model carries no circular-progress diameter";
    let info = match kind {
        CircleKind::Value | CircleKind::ValueLarge => info
            .not_themeable("size", determinate_size)
            .instance("animation", if reduce_motion {
                "none: reduced motion is on, so a change of value jumps to it (gpui-base/motion.rs, transition_with_status); this one's value never changes either"
            } else {
                "a change of value sweeps the arc over the theme's duration_normal and easing_move (progress/progress_circle.rs, ProgressCircle::render); this one's value never changes, so it stands still"
            }),
        CircleKind::Indeterminate if styled => info
            .config("size", "spinner.diameter, whole, given as the circle's style: a ProgressCircle given it as a Size::Size draws 0.75 of it, where a Spinner takes it whole, and refines itself with its style last (progress/progress_circle.rs, ProgressCircle)"),
        CircleKind::Indeterminate => info.not_themeable("size", determinate_size),
    };
    let info = match kind {
        CircleKind::Value => info.instance("value", "73%, at the default Size"),
        CircleKind::ValueLarge => info.instance("value", "100%, at Size::Large"),
        CircleKind::Indeterminate if reduce_motion => info.instance("animation", "none: reduced motion is on, so the 1s loop holds at its start, where both ends of the arc are at 0 and no arc is drawn -- only the track shows (progress/progress_circle.rs, ProgressCircle::render_circle; gpui/elements/animation.rs, AnimationExt)"),
        CircleKind::Indeterminate => info.instance("animation", "the arc's two ends chase each other round a 1s loop, a literal (progress/progress_circle.rs, ProgressCircle::render): the colours hold still and only the arc's extent moves. Under reduced motion the loop holds at its start, where no arc is drawn"),
    };
    info.not_themeable("track opacity", "the same progress_bar colour at 20%: the model states one bar colour, and the track is derived from it (progress/progress_circle.rs, ProgressCircle::render_circle)")
        .not_themeable("stroke width", "15% of the diameter, capped at 5px (progress/progress_circle.rs, ProgressCircle::render_circle stroke_width)")
}

/// gpui-component's `Spinner` of `kind`: every kind's without a native
/// theme, and, where the `widgets` feature is off, under one too (with it,
/// `native_spinner` describes the theme-drawn one), and where the
/// theme-drawn one cannot draw its own. A Medium one takes
/// `native_theme_gpui::geometry::spinner_size` where a native theme is installed, whose
/// line is recorded where `demo::spinner` applies it; `styled` is whether it
/// did. It is drawn while gpui's `reduce_motion` is as given. Its colour is
/// `native`'s `spinner.color`, which `demo::spinner` hands `Spinner::color`,
/// where a native theme is installed.
pub fn spinner(
    t: &Theme,
    kind: SpinnerKind,
    styled: bool,
    reduce_motion: bool,
    native: Option<&NtTheme>,
) -> WidgetInfo {
    let info = WidgetInfo::new("Spinner")
        .variant(kind.name())
        .not_themeable(
            "own icons",
            super::own_icons("Loader, the icon it turns (gpui-component/spinner.rs, Spinner::new)"),
        );
    let info = match native {
        Some(r) => info.color(claim(
            "icon",
            "spinner.color",
            stated(r.spinner.color),
            "showcase",
        )),
        // No colour of its own: the Loader icon takes the text colour it
        // inherits (spinner.rs:64-66, icon.rs:303), which the showcase sets
        // on its window.
        None => info.color(claim(
            "icon, inherited foreground",
            "foreground",
            t.foreground,
            "showcase",
        )),
    };
    let info = match kind {
        SpinnerKind::Small => info.instance("size", "Small via the Size enum: size_3p5, a rem (icon.rs, Icon::into_svg)"),
        SpinnerKind::Large => info.instance("size", "Large via the Size enum: size_6, a rem (icon.rs, Icon::into_svg)"),
        SpinnerKind::Medium if styled => info,
        SpinnerKind::Medium => info.instance("size", "Medium, upstream's default (gpui-component/spinner.rs, Spinner::new): size_4, a rem (icon.rs, Icon::into_svg)"),
    };
    info.not_themeable("animation speed", "a 0.8s private field with no setter, and not one of the theme's motion tokens (gpui-component/spinner.rs, Spinner) -- nothing to write, upstream or here")
        .instance("animation", if reduce_motion {
            "none: reduced motion is on, so the Loader icon stands still at its start angle and no frames are drawn for it (gpui-component/spinner.rs, Spinner::render; gpui/elements/animation.rs, AnimationExt)"
        } else {
            "the Loader icon turns a full circle every 0.8s; only its angle moves, its colour holds (gpui-component/spinner.rs, Spinner::render)"
        })
}

/// A `Skeleton` placeholder, `secondary` or not, `height` tall and `width`
/// wide where the showcase gives it one, rounded with `radius_lg` or with
/// `radius`, drawn while gpui's `reduce_motion` is as given.
pub fn skeleton(
    t: &Theme,
    secondary: bool,
    height: f32,
    width: Option<f32>,
    radius_lg: bool,
    reduce_motion: bool,
) -> WidgetInfo {
    let info = WidgetInfo::new("Skeleton");
    // The fill is what is painted at the top of the pulse: the whole
    // element's opacity then falls to half and rises again
    // (skeleton.rs:49-57), a mid-pulse colour no swatch could hold. Under
    // reduced motion the pulse holds its start, full opacity, so the fill
    // is simply what is painted.
    let info = match (secondary, reduce_motion) {
        (true, false) => info.variant("secondary").color(claim(
            "bg, skeleton at 50% (skeleton.rs:44), at the pulse's peak",
            "skeleton",
            t.skeleton.opacity(0.5),
            "gpui-component/skeleton.rs:44",
        )),
        (true, true) => info.variant("secondary").color(claim(
            "bg, skeleton at 50% (skeleton.rs:44)",
            "skeleton",
            t.skeleton.opacity(0.5),
            "gpui-component/skeleton.rs:44",
        )),
        (false, false) => info.color(claim(
            "bg, at the pulse's peak",
            "skeleton",
            t.skeleton,
            "gpui-component/skeleton.rs:46",
        )),
        (false, true) => info.color(claim(
            "bg",
            "skeleton",
            t.skeleton,
            "gpui-component/skeleton.rs:46",
        )),
    };
    let info = if radius_lg {
        info.config(
            "border-radius",
            format!("radius_lg: {}px", t.radius_lg.as_f32()),
        )
    } else {
        info.config("border-radius", format!("radius: {}px", t.radius.as_f32()))
    };
    info.not_themeable("animation", "a 2s literal, and unlike the Accordion's or the Switch's it is not one of the theme's motion tokens (skeleton.rs, Skeleton) -- nothing to write, upstream or here")
        .instance("pulse", if reduce_motion {
            "none: reduced motion is on, so the placeholder holds the pulse's start, full opacity, and no frames are drawn for it (skeleton.rs, Skeleton::render; gpui/elements/animation.rs, AnimationExt)"
        } else {
            "the whole placeholder fades from full opacity to half and back on a bounced 2s loop (skeleton.rs, Skeleton::render); its fill holds, so the swatch is the fill at the top of the pulse"
        })
        .instance("shape", match width {
            Some(width) => format!("{height}px tall and {width}px wide, the showcase's sizes; its rounding is the theme's, not a number of its own"),
            None => format!("{height}px tall and as wide as its column, the showcase's sizes; its rounding is the theme's, not a number of its own"),
        })
}

/// A `ShimmerText` of `kind` reading `text`, drawn while gpui's
/// `reduce_motion` is as given.
pub fn shimmer_text(t: &Theme, kind: ShimmerKind, text: &str, reduce_motion: bool) -> WidgetInfo {
    let info = WidgetInfo::new("ShimmerText").variant(kind.name());
    let info = match kind {
        ShimmerKind::Default | ShimmerKind::Reverse => info.color(claim(
            "text, inherited foreground",
            "foreground",
            t.foreground,
            "showcase",
        )),
        ShimmerKind::Slow => info.color(claim(
            "text",
            "muted_foreground",
            t.muted_foreground,
            "showcase",
        )),
    };
    let info = info
        .not_themeable("highlight", "the text colour mixed with background (light) or foreground (dark) -- or with the other one where the text's lightness is within 0.1 of it, as the Default and Reverse kinds' foreground text is in a dark theme -- at 75%/60% peak (gpui-component/shimmer.rs:14, MIN_HIGHLIGHT_LIGHTNESS_GAP; :444-450, MIN_HIGHLIGHT_LIGHTNESS_GAP, in shimmer_highlight_color)")
        .not_themeable("reduced motion", "gpui's App::reduce_motion: the text renders once, unanimated (shimmer.rs, ShimmerText::render)")
        .not_themeable("sweep", "2s by default, a literal rather than a motion token (shimmer.rs, ShimmerStyle)")
        .instance("animation", if reduce_motion {
            "none: reduced motion is on, so the text is drawn plain, with no highlight (shimmer.rs, ShimmerText::render)"
        } else {
            "only the highlight band moves, painted over glyphs whose own colour holds (shimmer.rs, ShimmerGlyphs::paint_highlight)"
        });
    let info = match kind {
        ShimmerKind::Default => info.instance("sweep", "the default: 2s, left to right, the highlight's half-width 30% of the text"),
        ShimmerKind::Slow => info.instance("sweep", "3s, left to right; the text is the showcase's muted_foreground, which the highlight is mixed from"),
        ShimmerKind::Reverse => info.instance("sweep", "2s, right to left, the highlight's half-width 50% of the text"),
    };
    info.instance("text", text.to_string())
}

/// The `Empty` state, its media `icon` of the chosen icon theme at `large`
/// where a native theme is installed and states it --
/// `native_theme_gpui::geometry::icon_size_large`, whose line is recorded where
/// `demo::empty` applies it -- and at upstream's size where none is, or it
/// states none (`large` is `None`).
pub fn empty(
    t: &Theme,
    title: &str,
    description: &str,
    icon: &SampleIcon,
    large: Option<Size>,
) -> WidgetInfo {
    let media_frame = match (icon.shown(), large) {
        (true, Some(_)) => {
            "2rem square -- the platform's font, not a literal -- and settable: EmptyMedia applies the caller's refinement last (empty.rs, EmptyMedia). Nothing sizes it to the icon inside, so the showcase gives it icons.sizes.large as its least width and height, and the frame grows with an icon larger than 2rem"
        }
        (true, None) => {
            "2rem square -- the platform's font, not a literal -- and settable: EmptyMedia applies the caller's refinement last (empty.rs, EmptyMedia)"
        }
        (false, _) => {
            "2rem square -- the platform's font, not a literal -- and settable: EmptyMedia applies the caller's refinement last (empty.rs, EmptyMedia). It is empty: the chosen icon theme has no icon for it"
        }
    };
    let info = WidgetInfo::new("Empty")
        .color(claim(
            "media bg",
            "muted",
            t.muted,
            "gpui-component/empty.rs:219",
        ))
        // A raster icon keeps its own colours (`icon.note`).
        .colors((icon.shown() && !icon.is_raster()).then(|| claim(
            "media icon",
            "foreground",
            t.foreground,
            "gpui-component/empty.rs:220",
        )))
        .color(claim(
            "title",
            "foreground",
            t.foreground,
            "gpui-component/empty.rs:77",
        ))
        .color(claim(
            "description",
            "muted_foreground",
            t.muted_foreground,
            "gpui-component/empty.rs:319",
        ))
        .config(
            "media frame radius",
            format!("radius_tokens().lg: {}px", t.radius_tokens().lg.as_f32()),
        )
        .not_themeable("corner radius", "radius_tokens().xl on the Empty itself, which rounds nothing visible: the Empty paints no fill and draws no edge (empty.rs, Empty::render). The rounding that shows is the media frame's (empty.rs, EmptyMedia)")
        .not_themeable("edge", "none drawn: Empty sets border_dashed and border_color(border) but no border width, so its edge is 0px wide (empty.rs, Empty::render). It is Styled and applies the caller's refinement last, so a caller's border width would draw it, dashed, in border")
        .not_themeable("media frame", media_frame)
        .instance("media icon", icon.note("the media frame is empty"))
        .instance("title", title.to_string())
        .instance("description", description.to_string())
        .instance("action", "the Refresh Button, which reports itself");
    match (icon.shown(), large) {
        (true, Some(Size::Size(large))) => info.config(
            "icon size",
            format!("icons.sizes.large, {}px, through geometry::icon_size_large", px_text(large.as_f32())),
        ),
        (true, Some(size)) => info.config(
            "icon size",
            format!("icons.sizes.large through geometry::icon_size_large, which gives gpui-component's {} size", super::buttons::size_name(size)),
        ),
        (true, None) => info.config(
            "icon size",
            format!("upstream's size, one rem: the media frame's text_base, {}px at this font_size, which the icon takes where it is given no size of its own (empty.rs, EmptyMedia), as no native theme is installed or it states no icons.sizes.large", px_text(t.font_size.as_f32())),
        ),
        (false, _) => info,
    }
}

/// A `Tag` of `kind`, `outline` or not, reading `label`.
pub fn tag(t: &Theme, kind: TagKind, outline: bool, label: &str) -> WidgetInfo {
    // (name, fill, text, edge, text when outlined), each read in its
    // variant's arm of TagVariant's bg, fg and border. No arm branches on
    // the mode.
    let (name, fill, text, edge, outlined_text) = match kind {
        TagKind::Primary => (
            "Primary",
            claim("bg", "primary", t.primary, "gpui-component/tag.rs:28"),
            claim(
                "text",
                "primary_foreground",
                t.primary_foreground,
                "gpui-component/tag.rs:74",
            ),
            claim("border", "primary", t.primary, "gpui-component/tag.rs:47"),
            claim("text", "primary", t.primary, "gpui-component/tag.rs:72"),
        ),
        TagKind::Secondary => (
            "Secondary",
            claim("bg", "secondary", t.secondary, "gpui-component/tag.rs:29"),
            claim(
                "text",
                "secondary_foreground",
                t.secondary_foreground,
                "gpui-component/tag.rs:81",
            ),
            claim("border", "border", t.border, "gpui-component/tag.rs:48"),
            claim(
                "text",
                "muted_foreground",
                t.muted_foreground,
                "gpui-component/tag.rs:79",
            ),
        ),
        TagKind::Danger => (
            "Danger",
            claim("bg", "danger", t.danger, "gpui-component/tag.rs:30"),
            claim(
                "text",
                "danger_foreground",
                t.danger_foreground,
                "gpui-component/tag.rs:88",
            ),
            claim("border", "danger", t.danger, "gpui-component/tag.rs:49"),
            claim("text", "danger", t.danger, "gpui-component/tag.rs:86"),
        ),
        TagKind::Success => (
            "Success",
            claim("bg", "success", t.success, "gpui-component/tag.rs:31"),
            claim(
                "text",
                "success_foreground",
                t.success_foreground,
                "gpui-component/tag.rs:95",
            ),
            claim("border", "success", t.success, "gpui-component/tag.rs:50"),
            claim("text", "success", t.success, "gpui-component/tag.rs:93"),
        ),
        TagKind::Warning => (
            "Warning",
            claim("bg", "warning", t.warning, "gpui-component/tag.rs:32"),
            claim(
                "text",
                "warning_foreground",
                t.warning_foreground,
                "gpui-component/tag.rs:102",
            ),
            claim("border", "warning", t.warning, "gpui-component/tag.rs:51"),
            claim("text", "warning", t.warning, "gpui-component/tag.rs:100"),
        ),
        TagKind::Info => (
            "Info",
            claim("bg", "info", t.info, "gpui-component/tag.rs:33"),
            claim(
                "text",
                "info_foreground",
                t.info_foreground,
                "gpui-component/tag.rs:109",
            ),
            claim("border", "info", t.info, "gpui-component/tag.rs:52"),
            claim("text", "info", t.info, "gpui-component/tag.rs:107"),
        ),
    };
    let info = WidgetInfo::new("Tag").variant(if outline {
        format!("{name}, outline")
    } else {
        name.to_string()
    });
    let (info, painted) = if outline {
        (
            info.not_themeable("outlined fill", "transparent_white(), a literal: an outlined Tag drops its variant background entirely, keeping only the border and the text (gpui-component/tag.rs, Tag::render)"),
            vec![outlined_text, edge],
        )
    } else {
        (info, vec![fill, text, edge])
    };
    painted
        .into_iter()
        .fold(info, WidgetInfo::color)
        .config("border-radius", format!("radius: {}px", t.radius.as_f32()))
        .not_themeable("padding", "px_2p5 / py_1 at the default Size -- rems, so the platform's font -- and settable: Tag applies the caller's refinement last (gpui-component/tag.rs, Tag::render): the model's tag and badge, where a theme states them, come through geometry::tag and geometry::status_tag, as on the Tags by those builders below, and this one shows the variant as upstream draws it")
        .not_themeable("palette tags", "TagVariant::Color takes a colour of upstream's palette the caller names, white and black among them, and TagVariant::Custom any colour: neither reads the theme, so the showcase, which draws in the theme's colours alone, shows none (gpui-component/tag.rs, TagVariant)")
        .instance("label", label.to_string())
}

/// A `Badge` showing `count`, or a dot where it is `None`, on a Default
/// Button reading `label`, which reports
/// through the Badge. The Button's `geometry::button` line is recorded where
/// `demo::badge` applies it. Its count stands `overhang` past the Button's
/// right edge, and `next`, where another Badge follows, is the gap after it,
/// `layout.widget_gap`.
pub fn badge(
    t: &Theme,
    count: Option<usize>,
    label: &str,
    overhang: Pixels,
    next: Option<Option<Pixels>>,
) -> WidgetInfo {
    let info = WidgetInfo::new("Badge");
    let info = match count {
        Some(count) => info
            .variant("count")
            .color(claim("fill", "red", t.red, "gpui-component/badge.rs:91"))
            .not_themeable("text", "black or white, whichever contrasts more with the fill, as the fill is given through Badge::color, though it is the default one: on that default upstream letters white, whatever the colour (gpui-component/badge.rs, content_color)")
            .not_themeable("size", "none: a count badge is as wide as its digits, at least 0.875rem, with its text at a 10px literal at every Size. px(10) / px(16) / px(24) per Size is an icon badge's, which this demo does not show (gpui-component/badge.rs, Badge::render)")
            .not_themeable("padding", "0.125rem on a count badge at every Size, on a pill no caller can reach: Badge applies its refinement to the wrapper around the badged element, and the pill is an absolute child built after it (gpui-component/badge.rs, Badge::render). Where a theme states a badge, widgets::Badge draws it (native-theme-gpui/widgets/badge.rs, Badge)")
            .instance("count", count.to_string()),
        None => info
            .variant("dot")
            .color(claim("dot fill", "red", t.red, "gpui-component/badge.rs:91"))
            .not_themeable("size", "a 6px literal at every Size, on a pill no caller can reach: Badge applies its refinement to the wrapper around the badged element, and the pill is an absolute child built after it (gpui-component/badge.rs, Badge::render). Where a theme states a badge, widgets::Badge draws it (native-theme-gpui/widgets/badge.rs, Badge)"),
    };
    info.not_themeable("fill, overridden", "Badge::color replaces it; red is only the default")
        // The overhang's text is written in the call, so the prose gate
        // holds its citation to upstream's lines.
        .instance(
            "next badge",
            next_badge(
                overhang,
                next,
                if overhang > px(0.) {
                    format!(
                        "the {}px its count stands past the Button's right edge, BADGE_COUNT_OVERHANG a character (gpui-component/badge.rs:158-162, Size::Medium)",
                        px_text(overhang.as_f32())
                    )
                } else {
                    "no overhang: its dot stands inside the Button (gpui-component/badge.rs, Badge::render)".to_string()
                },
            ),
        )
        .instance("badged element", format!("a Default Button reading {label}. The Badge is exactly as large as the Button -- its pill is an absolute child -- so the Button reports through the Badge (gpui-component/badge.rs, Badge::render). Its own colours are a Default Button's, which the Buttons page's Default Button states"))
}

/// The space a Badge keeps after it: `next` (`layout.widget_gap`) from its
/// count to the next Badge, where one follows, and the `overhang` the count
/// stands past the Button's right edge, which `count` says.
fn next_badge(overhang: Pixels, next: Option<Option<Pixels>>, count: String) -> String {
    match next {
        Some(Some(gap)) => format!(
            "{}px after the Button: layout.widget_gap, {}px, from the count to the next Badge, as the controls of a row are apart, and {count}",
            px_text(gap.as_f32() + overhang.as_f32()),
            px_text(gap.as_f32()),
        ),
        Some(None) => format!(
            "{}px after the Button, {count}: layout.widget_gap is unstated, so nothing parts the count from the next Badge",
            px_text(overhang.as_f32()),
        ),
        None => "none: the last Badge of its row".to_string(),
    }
}

/// A `Marker` of `kind` reading `text`. A Plain one shows `plain_icon`, of
/// the chosen icon theme, which takes `geometry::icon_size_small` where a
/// native theme is installed, whose line is recorded where `demo::marker`
/// applies it.
pub fn marker(
    t: &Theme,
    kind: MarkerKind,
    text: &str,
    reduce_motion: bool,
    plain_icon: Option<&SampleIcon>,
) -> WidgetInfo {
    let variant = match plain_icon {
        Some(icon) if !icon.shown() => "Plain, its text alone",
        _ => kind.name(),
    };
    let info = WidgetInfo::new("Marker").variant(variant).color(claim(
        "text",
        "muted_foreground",
        t.muted_foreground,
        "gpui-component/marker.rs:247",
    ));
    let info = match plain_icon {
        Some(icon) => info.instance("icon", icon.note("the Marker shows its text alone")),
        None => info,
    };
    let info = match kind {
        // A raster icon keeps its own colours (`icon.note`).
        MarkerKind::Plain
            if plain_icon.is_some_and(|icon| icon.shown() && !icon.is_raster()) =>
        {
            info.color(claim(
                "icon, the row's text colour",
                "muted_foreground",
                t.muted_foreground,
                "gpui-component/marker.rs:247",
            ))
        }
        MarkerKind::Plain => info,
        MarkerKind::Separator => info.color(claim(
            "separator line",
            "border",
            t.border,
            "gpui-component/marker.rs:265",
        )),
        MarkerKind::Border => info.color(claim(
            "bottom border",
            "border",
            t.border,
            "gpui-component/marker.rs:254",
        )),
        MarkerKind::Spinner => info
            .not_themeable(
                "own icons",
                super::own_icons("the Loader of the Spinner it adds (gpui-component/spinner.rs, Spinner::new)"),
            )
            .color(claim(
                "spinner, the row's text colour",
                "muted_foreground",
                t.muted_foreground,
                "gpui-component/marker.rs:247",
            ))
            .instance("spinner", if reduce_motion {
                "added by the Marker itself, loading with no icon slot: an XSmall Spinner, standing still at its start angle while reduced motion is on (marker.rs, Marker::render; gpui/elements/animation.rs, AnimationExt)"
            } else {
                "added by the Marker itself, loading with no icon slot: an XSmall Spinner turning every 0.8s, a literal; only its angle moves (marker.rs, Marker::render; gpui-component/spinner.rs, Spinner)"
            }),
        MarkerKind::Shimmer if reduce_motion => info
            .not_themeable("shimmer", "none while reduced motion is on: the content slot falls back to plain text (marker.rs, MarkerContent::render)")
            .instance("animation", "none: reduced motion is on, so the text is drawn plain, with no highlight (marker.rs, MarkerContent::render)"),
        MarkerKind::Shimmer => info
            .not_themeable("shimmer", "the loading highlight ShimmerText paints, on the content slot only (marker.rs, Marker::render MarkerChild::Content)")
            .instance("animation", "only the highlight band moves, painted over text whose own colour holds (shimmer.rs, ShimmerGlyphs::paint_highlight)"),
    };
    info.not_themeable("row gap", "gap_2, 0.5rem -- the platform's font -- and settable: Marker applies the caller's refinement last (marker.rs, Marker::render)")
        .instance("text", text.to_string())
}

/// A tooltip reading `text` on a Button reading `label`, which
/// reports through the tooltip: the popup is drawn on a layer above the
/// page, where nothing of the showcase can wrap it. `built` is the kind of
/// the trigger where the application built the tooltip itself, and `None`
/// where `Button::tooltip` gave it; `styled` is whether it is refined
/// by `geometry::tooltip`, whose lines are recorded where
/// `demo::built_tooltip_button` applies it; `delay` is the theme's
/// `timings.tooltip_show_ms`, which the showcase gives a built tooltip's
/// element, and `defaults` the application-wide `TooltipDefaults` a
/// `Button::tooltip` waits, where `apply` installed that delay.
pub fn tooltip(
    t: &Theme,
    built: Option<ButtonKind>,
    styled: bool,
    delay: Option<Duration>,
    defaults: TooltipDefaults,
    label: &str,
    text: &str,
) -> WidgetInfo {
    let info = WidgetInfo::new("Tooltip")
        .variant(if built.is_some() {
            "built by the application"
        } else {
            "Button::tooltip"
        })
        // geometry::tooltip paints the fill, the edge and the text with
        // tooltip.panel.fill, .panel.stroke.color and .text's colour, which
        // no ThemeColor field holds, over upstream's, and rounds it with the
        // platform's corner radius: its geometry line names them.
        .colors(if built.is_some() && styled {
            Vec::new()
        } else {
            tooltip_colours(t, true)
        });
    let info = if built.is_some() && styled {
        info
    } else {
        info.config("border-radius", format!("radius: {}px", t.radius.as_f32()))
    };
    let info = match (built.is_some(), delay) {
        (true, Some(delay)) => info.config("delay", format!("timings.tooltip_show_ms, {}ms: gpui's own tooltip, set on an element rather than through Button::tooltip, which the showcase gives the theme's delay through the element's own tooltip_show_delay (native-theme-gpui/mapping.rs, tooltip_show_delay; gpui/elements/div.rs, tooltip_show_delay, line 1754)", delay.as_millis())),
        (true, None) => info.not_themeable("delay", "500ms: gpui's own tooltip, set on an element rather than through Button::tooltip, so it waits gpui's default (gpui/elements/div.rs, DEFAULT_TOOLTIP_SHOW_DELAY, lines 52 and 3850) unless the element's own tooltip_show_delay sets another (gpui/elements/div.rs, tooltip_show_delay, line 1754), which the showcase sets to the theme's timings.tooltip_show_ms where the theme states one; this one states none, or no native theme is installed"),
        (false, _) => info,
    };
    let info = if built.is_some() {
        info.not_themeable("position", "gpui's own sits a pixel off the pointer (gpui/window.rs, prepaint_tooltip), in the window on both engines")
            .instance("why built", "Button::tooltip takes a string and builds the tooltip itself (button/button.rs, Button::tooltip), so the only way to a refined one is to build it with Tooltip::element: the one place the platform's tooltip padding, radius and text colour reach the popup. The width is the content element's, geometry::tooltip_content's: for a tooltip without a key binding, as this one, Tooltip::new with the theme's tooltip.panel.max_size[0] on the popup is the same bubble, since gpui-component 0.10.0 gives the text's box no minimum width and clips it (gpui-component/tooltip.rs, Tooltip::render); with a key binding the two differ: the content's width counts the text alone, so the popup grows past tooltip.panel.max_size[0] by the key and the gap before it, where the width on the popup keeps it within tooltip.panel.max_size[0] and wraps the text beside the key, which is why the chrome's tooltips, which show a key binding, are Tooltip::new with the width on the popup")
    } else {
        let (show, grace) = (
            defaults.show_delay().as_millis(),
            defaults.grace_period().as_millis(),
        );
        let info = match delay {
            Some(_) => info.config("delay", format!("timings.tooltip_show_ms, {show}ms to show, and {grace}ms of grace: Button::tooltip goes through the tooltip overlay of gpui-component's WindowState root plugin (root.rs, WindowState::tooltip_overlay), which waits the application-wide TooltipDefaults (gpui-base/tooltip.rs, TooltipDefaults, lines 58-125), where apply installed the theme's delay, and its timings.tooltip_linger_ms as the grace period where stated (native-theme-gpui/lib.rs, install_tooltip_timing); it waits that long also after a tooltip of widgets::hosted_tooltip, whose timings.tooltip_reshow_delay_ms is for its own kind alone; the trigger sets no delay of its own (button/button.rs, Button::tooltip_show_delay, line 447)")),
            None => info.not_themeable("delay", format!("{show}ms to show and {grace}ms of grace: Button::tooltip goes through the tooltip overlay of gpui-component's WindowState root plugin (root.rs, WindowState::tooltip_overlay), which waits the application-wide TooltipDefaults (gpui-base/tooltip.rs, TooltipDefaults, lines 58-125) unless the trigger sets its own (button/button.rs, Button::tooltip_show_delay, line 447). The theme states no timings.tooltip_show_ms, or no native theme is installed, so the delay is the application's -- gpui-base's 500ms where it installed none (native-theme-gpui/lib.rs, install_tooltip_timing), and the showcase installs none")),
        };
        info
            .not_themeable("position", "beside its trigger, unless Button::tooltip_placement pins a side (gpui-base/tooltip.rs, TooltipPositioner): on the default engine flipping to stay in the window; with GPUI Fast shown on a surface of its own, beyond the window where the platform can (gpui-base/beyond_window.rs, ExtendBeyondWindow)")
            .not_themeable("size change", "where the theme's tooltip.glides is false, and apply so turned TooltipDefaults' move transition off (native-theme-gpui/lib.rs, install_tooltip_timing), none: the next tooltip stands at its place at once; else, moving from one tooltip to another on the same row, the bubble slides and grows or shrinks to the new one's size over 200ms, a literal (gpui-component/tooltip.rs, SLIDE_DURATION; render_tooltip); under gpui's App::reduce_motion, which apply switches on where the platform asks for less motion, it is drawn at the new size at once, as every animation gpui runs (gpui/elements/animation.rs, AnimationExt)")
    };
    let trigger = match built {
        Some(ButtonKind::Bordered) => format!(
            "a Button reading {label}, built with native_theme_gpui::variants::bordered_button, which reports through its tooltip. Its own colours are the Basic page's Button's, which that Button states"
        ),
        _ => format!(
            "a Default Button reading {label}, which reports through its tooltip. Its own colours are a Default Button's, which the Buttons page's Default Button states"
        ),
    };
    info.instance("trigger", trigger)
        .instance("text", text.to_string())
}

/// What upstream's `Tooltip` paints: its surface and edge, and, with
/// `text`, its text -- which a Tooltip refined by `geometry::tooltip` takes
/// from the tooltip's own fields instead. A Button's own tooltip is upstream's, so the
/// window's toolbar buttons and the status bar's side-panel toggle report
/// these too.
pub(super) fn tooltip_colours(t: &Theme, text: bool) -> Vec<ColorClaim> {
    let mut claims = vec![
        claim(
            "tooltip bg",
            "popover",
            t.popover,
            "gpui-component/tooltip.rs:120",
        ),
        claim(
            "tooltip border",
            "border",
            t.border,
            "gpui-component/tooltip.rs:124",
        ),
    ];
    if text {
        claims.push(claim(
            "tooltip text",
            "popover_foreground",
            t.popover_foreground,
            "gpui-component/tooltip.rs:121",
        ));
    }
    claims
}

/// The `Notification` of `severity` a Default Button reading `label`
/// pushes, which reports through the Button: upstream draws the
/// notification on the notification layer of gpui-component's `WindowState`
/// root plugin, where nothing of the showcase can wrap
/// it. The Button's `geometry::button` line is recorded where
/// `demo::notification_button` applies it.
pub fn notification(t: &Theme, severity: Severity, label: &str, message: &str) -> WidgetInfo {
    let own = super::own_icons(&format!(
        "its kind's icon, {} (notification.rs, NotificationType::icon), and Close on the close button it shows under the pointer (notification.rs, Notification)",
        severity.upstream_icon()
    ));
    notification_of(t, severity, label, message, own)
}

/// The Info `Notification` without a close button a Default Button reading
/// `label` pushes (`demo::unclosable_notification_button`), which reports
/// through the Button as [`notification`]'s does.
pub fn unclosable_notification(t: &Theme, label: &str, message: &str) -> WidgetInfo {
    let own = super::own_icons(&format!(
        "its kind's icon, {} (notification.rs, NotificationType::icon); the Close icon goes with the close button it does not draw",
        Severity::Info.upstream_icon()
    ));
    notification_of(t, Severity::Info, label, message, own)
        .instance("not closable", "Notification::closable(false): no close button under the pointer, and a middle click on it does nothing; a click on it dismisses it only where the application gives it an on_click (gpui-component/notification.rs, Notification::closable). It goes by its autohide, and the application can take it away itself")
}

/// What [`notification`] and [`unclosable_notification`] share, with what
/// `own` says of its icons.
fn notification_of(
    t: &Theme,
    severity: Severity,
    label: &str,
    message: &str,
    own: String,
) -> WidgetInfo {
    let icon = match severity {
        Severity::Info => claim("icon", "info", t.info, "gpui-component/notification.rs:50"),
        Severity::Success => claim(
            "icon",
            "success",
            t.success,
            "gpui-component/notification.rs:51",
        ),
        Severity::Warning => claim(
            "icon",
            "warning",
            t.warning,
            "gpui-component/notification.rs:52",
        ),
        Severity::Error => claim(
            "icon",
            "danger",
            t.danger,
            "gpui-component/notification.rs:53",
        ),
    };
    WidgetInfo::new("Notification")
        .variant(severity.name())
        .not_themeable("own icons", own)
        .color(claim(
            "bg",
            "popover",
            t.popover,
            "gpui-component/notification.rs:475",
        ))
        .color(claim(
            "border",
            "border",
            t.border,
            "gpui-component/notification.rs:474",
        ))
        .color(icon)
        .not_themeable("icon place", format!("in the text's flow before the title, in a box one first line tall, {}, the title's line height, so centred on the first line (gpui-component/notification.rs, first_line_height and Render for Notification)", super::rems_text(crate::demo::NOTIFICATION_FIRST_LINE, t)))
        .config("border-radius", format!("radius_lg: {}px", t.radius_lg.as_f32()))
        .not_themeable("animation", "module consts, 400ms in and 200ms out, not the theme's motion tokens (notification.rs, Notification)")
        .not_themeable("autohide", "after 5s, a literal, unless Notification::autohide(false) or an action keeps it open (notification.rs, ToastOptions)")
        .instance("trigger", format!("a Default Button reading {label}: a click pushes the notification through WindowExt::push_notification. Its own colours are a Default Button's, which the Buttons page's Default Button states"))
        .instance("message", message.to_string())
}

/// The Feedback page's `LiveRegion`, after `count` presses of the Count
/// button beside it.
pub fn live_region(t: &Theme, count: usize) -> WidgetInfo {
    WidgetInfo::new("LiveRegion")
        // A LiveRegion draws its text in a div, which paints no colour of its
        // own: the text takes the one the showcase sets on its window.
        .color(claim(
            "text, inherited",
            "foreground",
            t.foreground,
            "showcase",
        ))
        .config("font", format!("font_family: {}", t.font_family))
        .instance("role", "Status: assistive technology meets the text as one status node (gpui-component/live_region.rs, LiveRegion)")
        .instance("announcement", "polite: when the text changes, assistive technology announces it once the current speech has finished, without moving the focus or the reader's place; empty text announces nothing (gpui-component/live_region.rs, LiveRegion)")
        .instance("text", if count == 0 {
            "empty: the Count button beside it has not been pressed yet".to_string()
        } else {
            format!("Counted {count}: the Count button beside it, a Secondary Button with its own info, raises the count by one on each press")
        })
        .not_themeable("style", "it reads no theme value: it is styled as a div, and its text inherits the window's colour and font (gpui-component/live_region.rs, LiveRegion)")
}

/// The toast of `severity` a Standard Button reading `label` shows, reading
/// `message`, as `widgets::show_toast` draws it under `r`; it reports
/// through the Button, as [`notification`]'s.
#[cfg(feature = "widgets")]
pub fn drawn_toast(
    t: &Theme,
    r: &NtTheme,
    severity: Severity,
    label: &str,
    message: &str,
) -> WidgetInfo {
    let icon = match severity {
        Severity::Info => claim("icon", "info", t.info, "showcase"),
        Severity::Success => claim("icon", "success", t.success, "showcase"),
        Severity::Warning => claim("icon", "warning", t.warning, "showcase"),
        Severity::Error => claim("icon", "danger", t.danger, "showcase"),
    };
    let info = WidgetInfo::new("Toast").variant(severity.name());
    super::unstated_shadow(
        info,
        &r.popover.panel,
        "popover.panel",
        "toast_shadow, two layers",
    )
        .colors(stated_claim(
            "fill",
            "popover.panel.fill",
            fill_of(&r.popover.panel, "popover.panel.fill"),
            "showcase",
        ))
        .colors(edge_claim(
            "edge",
            "popover.panel.stroke.color",
            stroke_color_of(&r.popover.panel),
            stroke_width_of(&r.popover.panel),
            "showcase",
        ))
        .colors(stated_claim(
            "text",
            "popover.text.color",
            text_color_of(&r.popover.text),
            "showcase",
        ))
        .color(icon)
        .config("drawn by", "native_theme_gpui::widgets::show_toast, on gpui-base's toast stack: popover.panel with the shadows it states, its text in popover.text (native-theme-gpui/widgets/overlay/toast.rs)")
        .config("font", super::drawn_font(&r.popover.text, super::LINE_AT_THE_MULTIPLIER))
        .config("place", "Theme::notification's placement, margins, width and greatest number, gpui-component's settings")
        .not_themeable("motion and time", "gpui-component's: 400ms in, 200ms out, gone after 5s unless the pointer is on the stack; native-theme states none")
        .instance("trigger", format!("a Standard Button reading {label}: a click shows the toast"))
        .instance("message", message.to_string())
}

/// A theme-drawn `widgets::Message` of `severity` under `r`; `None` where
/// the theme leaves the message without a value it needs, so that
/// gpui-component's `Alert` stands in. With the message's close button
/// where `closable`. The caller adds what it says.
#[cfg(feature = "widgets")]
pub fn native_message(r: &NtTheme, severity: Severity, closable: bool) -> Option<WidgetInfo> {
    let kind = severity.status();
    let label = r.message.label(kind);
    let icon = r.message.icon(kind);
    if !super::part_drawn(
        &r.message.container(kind),
        "message.container",
        &label,
        "message.label",
    ) || !icon.stated.contains(native_theme::IconStated::SIZE)
    {
        return None;
    }
    let gap = r.message.icon_text_gap?;
    let info = WidgetInfo::new("Message");
    let info = if closable {
        info.instance("close", "a flat button with dialog-close at the end, a Tab stop; a click on it hides the message until the Feedback page is shown again (native-theme-gpui/widgets/message.rs, Message::on_close)")
    } else {
        info
    };
    Some(
        info
            .variant(severity.name())
            .colors(stated_claim(
                "fill",
                "message.container(kind).fill",
                fill_of(&r.message.container(kind), "message.container(kind).fill"),
                "showcase",
            ))
            .colors(edge_claim(
                "edge",
                "message.container(kind).stroke.color",
                stroke_color_of(&r.message.container(kind)),
                stroke_width_of(&r.message.container(kind)),
                "showcase",
            ))
            .colors(stated_claim(
                "text",
                "message.label(kind).color",
                text_color_of(&r.message.label(kind)),
                "showcase",
            ))
            .config("drawn by", "native_theme_gpui::widgets::Message: message.container of the kind in a part frame, message.icon and message.label in it (native-theme-gpui/widgets/message.rs, Message)")
            .config("font", format!("message.label(kind): {}, and the title semibold", super::drawn_font(&label, &super::typography::line_box_text(&r.typography, &label))))
            .config("icon", format!("IconRole::for_message of the kind, {}px, from the theme's own icon set in its own colours, message.icon(kind).size, message.icon_text_gap, {}px, before the text (native-theme-gpui/widgets/message.rs, Message)", px_text(icon.size), px_text(gap)))
            .config("symbol on the icon", {
                let symbol = r.message.symbol(kind);
                match native_theme::icons::message_symbol_name(kind, r.icons.set) {
                    Some(name) if symbol.stated.contains(native_theme::IconStated::SIZE) => format!(
                        "{name}, icons::message_symbol_name of the kind, {}px, message.symbol(kind).size, in message.symbol(kind).color, its middle on the icon's, where the system has the set's own icon (native-theme-gpui/widgets/message.rs, laid_on)",
                        px_text(symbol.size)
                    ),
                    _ => "none: the icon is one picture".to_string(),
                }
            })
            .config("text's place", match r.message.label_align {
                Some(native_theme::TitleAlign::Center) => "message.label_align: centred between the icon and the close button (native-theme-gpui/widgets/message.rs, Message)",
                Some(native_theme::TitleAlign::End) => "message.label_align: at the end of the room between the icon and the close button (native-theme-gpui/widgets/message.rs, Message)",
                Some(_) => "message.label_align: after the icon",
                None => "after the icon: message.label_align is not stated",
            })
            .not_themeable("padding", "message.container(kind)'s inside its line, and gpui-component's Alert's on a side the theme leaves unstated (native-theme-gpui/widgets/message.rs, PADDING)"),
    )
}

/// A filter's tag, drawn by the connector's `widgets::Tag` under `r`,
/// `selected` or not, ending in a remove button where `removable`; where
/// the theme leaves the tag without a value it needs, or no theme is
/// installed, what gpui-component's own `Tag` draws in its place.
#[cfg(feature = "widgets")]
pub fn filter_tag(
    t: &Theme,
    r: Option<&NtTheme>,
    selected: bool,
    removable: bool,
    label: &str,
) -> WidgetInfo {
    use native_theme_gpui::{state_fill_of, state_text_color_of};
    let drawn = r.filter(|r| {
        super::part_drawn(
            &r.tag.container(WidgetState::NONE),
            "tag.container",
            &r.tag.label(WidgetState::NONE),
            "tag.label",
        )
    });
    let Some(r) = drawn else {
        return tag(
            t,
            if selected {
                TagKind::Primary
            } else {
                TagKind::Secondary
            },
            false,
            label,
        )
        .config("drawn by", "gpui-component's own Tag: no native theme is installed, or it leaves tag.container or tag.label without a value gpui can take, so widgets::Tag draws upstream's in its place (native-theme-gpui/widgets/tag.rs, Tag::fallback)");
    };
    let text = r.tag.label(WidgetState::NONE);
    let info = WidgetInfo::new("Tag")
        .variant(match (selected, removable) {
            (true, _) => "a filter, chosen",
            (false, true) => "removable",
            (false, false) => "a filter",
        })
        .colors(stated_claim(
            "fill",
            "tag.container(NONE).fill",
            fill_of(
                &r.tag.container(WidgetState::NONE),
                "tag.container(NONE).fill",
            ),
            "showcase",
        ))
        .colors(stated_claim(
            "fill on hover",
            "tag.container(HOVER).fill",
            state_fill_of(
                &r.tag.container(WidgetState::HOVER),
                "tag.container(HOVER).fill",
            ),
            "showcase",
        ))
        .colors(stated_claim(
            "fill when pressed",
            "tag.container(PRESSED).fill",
            state_fill_of(
                &r.tag.container(WidgetState::PRESSED),
                "tag.container(PRESSED).fill",
            ),
            "showcase",
        ))
        .colors(stated_claim(
            "fill when chosen",
            "tag.container(CHECKED).fill",
            state_fill_of(
                &r.tag.container(WidgetState::CHECKED),
                "tag.container(CHECKED).fill",
            ),
            "showcase",
        ))
        .colors(edge_claim(
            "edge",
            "tag.container(NONE).stroke.color",
            stroke_color_of(&r.tag.container(WidgetState::NONE)),
            stroke_width_of(&r.tag.container(WidgetState::NONE)),
            "showcase",
        ))
        .colors(stated_claim(
            "text",
            "tag.label(NONE).color",
            text_color_of(&r.tag.label(WidgetState::NONE)),
            "showcase",
        ))
        .colors(stated_claim(
            "text when chosen",
            "tag.label(CHECKED).color",
            state_text_color_of(&r.tag.label(WidgetState::CHECKED)),
            "showcase",
        ))
        .config("drawn by", "native_theme_gpui::widgets::Tag on gpui-base's Button: tag.container at the state in a part frame, its text in tag.label (native-theme-gpui/widgets/tag.rs, Tag)")
        .config("font", format!("tag.label(NONE): {}", super::drawn_font(&text, &super::typography::line_box_text(&r.typography, &text))))
        .instance("label", label.to_string());
    if removable {
        info.instance("remove", "a flat button at its end with the icon theme's edit-delete-remove, else its window-close, which takes the tag away until the page is shown again and presses nothing but itself")
    } else {
        info.instance(
            "keys",
            "a Tab stop: Enter and a Space held down and let go choose it and let it go, as a click does",
        )
    }
}

/// A `Tag` of `severity`, or of none, in the theme's own look:
/// `geometry::status_tag` of the kind, or `geometry::tag`, whose line the
/// caller records. `stated` is the theme the builder refined it from, where
/// that states the part; without it the Tag is the variant's alone.
pub fn themed_tag(
    t: &Theme,
    stated: Option<&NtTheme>,
    severity: Option<Severity>,
    label: &str,
) -> WidgetInfo {
    let Some(r) = stated else {
        return tag(t, TagKind::of(severity), false, label);
    };
    let info = match severity {
        None => WidgetInfo::new("Tag")
            .variant("the theme's")
            .colors(stated_claim(
                "bg",
                "tag.container(NONE).fill",
                fill_of(
                    &r.tag.container(WidgetState::NONE),
                    "tag.container(NONE).fill",
                ),
                "showcase",
            ))
            .colors(edge_claim(
                "border",
                "tag.container(NONE).stroke.color",
                stroke_color_of(&r.tag.container(WidgetState::NONE)),
                stroke_width_of(&r.tag.container(WidgetState::NONE)),
                "showcase",
            ))
            .colors(stated_claim(
                "text",
                "tag.label(NONE).color",
                text_color_of(&r.tag.label(WidgetState::NONE)),
                "showcase",
            )),
        Some(severity) => badge_colours(
            WidgetInfo::new("Tag").variant(format!("the theme's, {}", severity.name())),
            r,
            severity,
        ),
    };
    info.instance("label", label.to_string())
}

/// `info` with the colours of `badge.container` and `badge.label` at the
/// status kind of `severity`.
fn badge_colours(info: WidgetInfo, r: &NtTheme, severity: Severity) -> WidgetInfo {
    let kind = severity.status();
    info.colors(stated_claim(
        "fill",
        "badge.container(kind).fill",
        fill_of(&r.badge.container(kind), "badge.container(kind).fill"),
        "showcase",
    ))
    .colors(edge_claim(
        "edge",
        "badge.container(kind).stroke.color",
        stroke_color_of(&r.badge.container(kind)),
        stroke_width_of(&r.badge.container(kind)),
        "showcase",
    ))
    .colors(stated_claim(
        "text",
        "badge.label(kind).color",
        text_color_of(&r.badge.label(kind)),
        "showcase",
    ))
}

/// The connector's `widgets::Badge` of `severity` under `r`, reading
/// `text`, over a Button reading `on` where that is given; where the theme
/// leaves the badge without a value it needs, or no theme is installed,
/// gpui-component's own stands in.
#[cfg(feature = "widgets")]
pub fn native_badge(
    t: &Theme,
    r: Option<&NtTheme>,
    severity: Severity,
    text: &str,
    on: Option<&str>,
) -> WidgetInfo {
    let drawn = r.filter(|r| {
        super::part_drawn(
            &r.badge.container(severity.status()),
            "badge.container",
            &r.typography
                .over_body(Some(&r.badge.label(severity.status()))),
            "badge.label",
        )
    });
    let info = match drawn {
        Some(r) => {
            let label = r
                .typography
                .over_body(Some(&r.badge.label(severity.status())));
            badge_colours(WidgetInfo::new("Badge"), r, severity)
                .config("drawn by", "native_theme_gpui::widgets::Badge: badge.container of the kind in a part frame, its text in badge.label, no narrower than it is high (native-theme-gpui/widgets/badge.rs, Badge)")
                .config("font", format!("badge.label(kind) over typography.body: {}", super::drawn_font(&label, &super::typography::line_box_text(&r.typography, &label))))
        }
        None => {
            let (name, colour) = match severity {
                Severity::Info => ("info", t.info),
                Severity::Success => ("success", t.success),
                Severity::Warning => ("warning", t.warning),
                Severity::Error => ("danger", t.danger),
            };
            WidgetInfo::new("Badge").config("drawn by", format!("gpui-component's own: no native theme is installed, or it leaves badge.container or badge.label without a value gpui can take, so widgets::Badge draws upstream's Badge for a count at the corner of a child and its Tag for a label or by itself, in the theme's {name} colour, {} (native-theme-gpui/widgets/badge.rs, Badge::fallback)", super::as_rgba(colour)))
        }
    };
    let info = info
        .variant(match on {
            Some(_) => format!("count, {}", severity.name()),
            None => severity.name().to_string(),
        })
        .instance("text", text.to_string());
    match on {
        Some(on) => info.instance("badged element", format!("a Standard Button reading {on}, whose top end corner the count stands out over, as gpui-component's Badge does")),
        None => info.instance("place", "by itself in the row: without children a Badge is a small label"),
    }
}
