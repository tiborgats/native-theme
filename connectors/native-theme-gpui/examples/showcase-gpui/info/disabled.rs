//! What the disabled Link of the Typography page and the disabled Slider of
//! the Inputs page report about themselves.

use gpui_component::theme::Theme;
#[cfg(feature = "widgets")]
use native_theme::{ResolvedTheme as NtTheme, WidgetState};
#[cfg(feature = "widgets")]
use native_theme_gpui::widgets::{LinkLook, SliderLook, ThumbOutline};

use super::{WidgetInfo, claim};
#[cfg(feature = "widgets")]
use super::{
    edge_claim,
    inputs::{drawn_or_upstream, upstream_thumb_outline},
    percent_text, stated, stroke_width_of,
};

/// What a click on a disabled sample does.
const NO_CLICK: &str = "none: it is disabled";

/// gpui-component's disabled `Link`; `underline` as [`super::typography::link`]
/// takes it.
pub fn link(t: &Theme, underline: Option<bool>) -> WidgetInfo {
    let info = WidgetInfo::new("Link").variant("disabled").color(claim(
        "text, at 50%",
        "link",
        t.link.opacity(0.5),
        "gpui-component/link.rs:82",
    ));
    // geometry::link removes the resting underline where the theme says so.
    let info = if underline == Some(false) {
        info
    } else {
        info.color(claim(
            "underline, at 50% of 50%",
            "link",
            t.link.opacity(0.25),
            "gpui-component/link.rs:84",
        ))
    };
    info.not_themeable("disabled", "gpui-component's own look: the whole Link at 50%, with the not-allowed cursor and no hover or press style (gpui-component/link.rs, RenderOnce for Link); geometry::link reads no link.label(DISABLED) for it")
        .instance("click", NO_CLICK)
}

/// The connector's disabled `widgets::Link` of the theme `r`, `look` its
/// look: what every theme-drawn Link's info says, of the disabled one.
#[cfg(feature = "widgets")]
pub fn native_link(r: &NtTheme, look: &LinkLook) -> WidgetInfo {
    super::typography::native_link(r, look)
        .variant("disabled")
        .instance("click", NO_CLICK)
}

/// gpui-component's disabled `Slider`.
pub fn slider(t: &Theme) -> WidgetInfo {
    WidgetInfo::new("Slider")
        .variant("disabled")
        .color(claim(
            "track, at 10%",
            "slider_bar",
            t.slider_bar.opacity(0.1),
            "gpui-component/slider.rs:219",
        ))
        .color(claim(
            "filled part, at 44% over the track, the two at 50%",
            "slider_bar",
            t.slider_bar.opacity(0.4 / 0.9),
            "gpui-component/slider.rs:219",
        ))
        .color(claim(
            "thumb, at 50% over the window's background",
            "slider_thumb",
            t.slider_thumb.opacity(0.5),
            "gpui-component/slider.rs:225",
        ))
        .not_themeable("disabled", "gpui-component's own look: the enabled Slider at 50%, its thumb at its value on a disc of the window's background, without the ring and the hover of an enabled one (gpui-component/slider.rs, RenderOnce for Slider); the model's slider.track, active_track and thumb at DISABLED have no route")
        .instance("drag and keys", "none: it is disabled, and no Tab stop")
}

/// The connector's disabled `widgets::Slider` of the theme `r`, each colour
/// as `SliderLook::of` and `ThumbOutline::of` give it, faded as the widget
/// fades it.
#[cfg(feature = "widgets")]
pub fn native_slider(r: &NtTheme) -> WidgetInfo {
    let info = WidgetInfo::new("Slider")
        .variant("disabled")
        .instance("drag and keys", "none: it is disabled, and no Tab stop");
    let drawn = drawn_or_upstream(
        SliderLook::of(r, true).map_err(|unstated| unstated.home()),
        r.colors.window.background.map(stated),
        None,
    );
    let (own, ground) = match drawn {
        Ok(drawn) => drawn,
        Err(home) => {
            return info.config("drawn by", format!("gpui-component's own disabled Slider, in upstream's colours and sizes: the theme states no value gpui can take at {home} (native-theme-gpui/widgets/slider.rs, Slider::render)"));
        }
    };
    let look = own.faded_over(ground);
    let info = info
        .color(claim(
            "rail",
            "slider.track(DISABLED).fill",
            look.track,
            "native-theme-gpui/widgets/slider.rs:257",
        ))
        .color(claim(
            "filled part",
            "slider.active_track(DISABLED).fill",
            look.fill,
            "native-theme-gpui/widgets/slider.rs:263",
        ))
        .color(claim(
            "thumb",
            "slider.thumb(DISABLED).fill",
            look.thumb_color,
            "native-theme-gpui/widgets/slider.rs:268",
        ))
        .config(
            "lines",
            "the rail's and the filled part's own, slider.track's and slider.active_track's stroke at DISABLED, each where the theme states one (native-theme-gpui/widgets/slider.rs, groove)",
        )
        .config(
            "disabled",
            if own.opacity < 1. {
                format!("the whole control at {} over the window's colors.window.background: slider.disabled_opacity, or gpui-component's own half where that fades nothing and no rule states a fill for DISABLED (native-theme-gpui/widgets/slider.rs, fade_of)", percent_text(own.opacity))
            } else {
                "no fade: the colours above as the theme states them for DISABLED (native-theme-gpui/widgets/slider.rs, fade_of)".to_owned()
            },
        );
    let read = ThumbOutline::of(r, true);
    match read {
        Ok(Some(outline)) => {
            let outline = outline.faded_over(ground, &own);
            info.colors(edge_claim(
                "thumb outline",
                "slider.thumb(NONE).stroke.color",
                outline.rest,
                stroke_width_of(&r.slider.thumb(WidgetState::NONE)),
                "native-theme-gpui/widgets/slider.rs:164",
            ))
        }
        Ok(None) => upstream_thumb_outline(info, None),
        Err(unstated) => upstream_thumb_outline(info, Some(unstated.home())),
    }
}
