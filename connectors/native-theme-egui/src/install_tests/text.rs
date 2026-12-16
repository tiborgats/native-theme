//! The 0.8.3 spec's E15: the caret's width, the font hinting and the lines under text an input
//! method is composing.

use egui::epaint::text::{HintingTarget, SmoothHinting};
use egui::{FontData, FontDefinitions, FontFamily, Stroke, TextStyle};
use native_theme::{
    Color, DecorationKind, FontHinting, FontStyle, Preset, ResolvedTheme, TextDecoration, Theme,
    ThemePatch, WidgetState,
};

use super::schemes;
use crate::fonts::{FontBytes, FontPlan};
use crate::{Note, Role, RoleVariant, ThemeAtlas, to_color32};

type Res<T> = Result<T, Box<dyn std::error::Error>>;

/// `preset`'s four themes, each changed by `edit`.
fn themes(preset: Preset, edit: impl Fn(&mut ResolvedTheme)) -> [ResolvedTheme; 4] {
    schemes(&Theme::preset(preset)).map(|mut r| {
        edit(&mut r);
        r
    })
}

/// The atlas of `themes`, with `plan` where given.
fn atlas(themes: &[ResolvedTheme; 4], plan: Option<FontPlan>) -> Res<ThemeAtlas> {
    let [light, light_inactive, dark, dark_inactive] = themes;
    let builder = ThemeAtlas::builder(light, light_inactive, dark, dark_inactive);
    Ok(match plan {
        Some(plan) => builder.fonts(plan),
        None => builder,
    }
    .build()?)
}

/// A plan with Ubuntu Light for the family of `r`'s body and `Hack` for the family "Hack".
fn plan(r: &ResolvedTheme) -> FontPlan {
    let body = &r.typography.body;
    let of = |plan: FontPlan, family: &str, bytes: &'static [u8]| {
        plan.face(
            family,
            body.weight,
            FontStyle::Normal,
            FontBytes::Static(bytes),
        )
    };
    let plan = of(
        FontPlan::new(),
        &body.family,
        epaint_default_fonts::UBUNTU_LIGHT,
    );
    of(plan, "Hack", epaint_default_fonts::HACK_REGULAR)
}

const SCHEMES: [egui::Theme; 2] = [egui::Theme::Light, egui::Theme::Dark];

/// K73: kde-breeze's caret is 1 wide; a theme that states no width keeps egui's, and so does a
/// width that is no length above 0, which is reported.
#[test]
fn the_caret_is_the_themes_width() -> Res<()> {
    let width = |atlas: &ThemeAtlas, scheme| {
        let styles = atlas.scheme(scheme);
        let base = styles.base.visuals.text_cursor.stroke.width;
        let field = styles.cell(Role::Input, RoleVariant::Normal);
        assert_eq!(field.visuals.text_cursor.stroke.width, base);
        base
    };
    let breeze = themes(Preset::KdeBreeze, |_| {});
    assert_eq!(breeze[0].caret.width, Some(1.0), "the premise");
    let adwaita = themes(Preset::Adwaita, |_| {});
    assert_eq!(adwaita[0].caret.width, None, "the premise");
    for scheme in SCHEMES {
        let own = scheme.default_style().visuals.text_cursor.stroke.width;
        assert_ne!(own, 1.0, "the premise: egui's own is another");
        assert_eq!(width(&atlas(&breeze, None)?, scheme), 1.0);
        assert_eq!(width(&atlas(&adwaita, None)?, scheme), own);
        for bad in [0.0, -1.0, f32::NAN, f32::INFINITY] {
            let atlas = atlas(
                &themes(Preset::KdeBreeze, |r| r.caret.width = Some(bad)),
                None,
            )?;
            assert_eq!(width(&atlas, scheme), own, "{bad}");
            let note = Note::ValueSanitised {
                path: "caret.width",
            };
            assert!(atlas.notes().contains(&note), "{bad}: {:?}", atlas.notes());
        }
    }
    Ok(())
}

/// `FontHinting::None` turns egui's hinting off in every style; any other value, and none, keeps
/// egui's.
#[test]
fn hinting_none_turns_eguis_hinting_off() -> Res<()> {
    for (hinting, on) in [
        (None, true),
        (Some(FontHinting::None), false),
        (Some(FontHinting::Slight), true),
        (Some(FontHinting::Medium), true),
        (Some(FontHinting::Full), true),
    ] {
        let atlas = atlas(
            &themes(Preset::KdeBreeze, |r| {
                r.typography.rendering.hinting = hinting;
            }),
            None,
        )?;
        for scheme in SCHEMES {
            assert!(
                scheme.default_style().visuals.text_options.font_hinting,
                "the premise"
            );
            let styles = atlas.scheme(scheme);
            assert_eq!(
                styles.base.visuals.text_options.font_hinting, on,
                "{hinting:?}"
            );
        }
    }
    Ok(())
}

/// `FontHinting::Slight` asks skrifa's light mode of every face the plan gave: the two chains'
/// heads and the face of a text drawn in a family of its own; egui's own faces behind them, and
/// every face under another value, keep egui's target.
#[test]
fn slight_hinting_lightens_the_plans_faces() -> Res<()> {
    let light = HintingTarget::Smooth(SmoothHinting {
        light: true,
        ..SmoothHinting::default()
    });
    let target = |data: &FontData| data.tweak.hinting_target;
    let menu = ThemePatch::from_toml(
        "[[widgets.menu.rules]]\nstates = []\nitem_label.family = \"Hack\"\n",
    )?;
    for (hinting, want) in [
        (Some(FontHinting::Slight), light),
        (Some(FontHinting::Medium), HintingTarget::default()),
        (Some(FontHinting::Full), HintingTarget::default()),
        (Some(FontHinting::None), HintingTarget::default()),
        (None, HintingTarget::default()),
    ] {
        let themes = schemes(&Theme::preset(Preset::KdeBreeze).with_patch(menu.clone())).map(
            |mut r: ResolvedTheme| {
                r.typography.rendering.hinting = hinting;
                r
            },
        );
        let atlas = atlas(&themes, Some(plan(&themes[0])))?;
        let defs = atlas.fonts().ok_or("the plan's definitions")?;
        let chain = defs
            .families
            .get(&FontFamily::Proportional)
            .ok_or("a Proportional chain")?;
        let (head, rest) = chain.split_first().ok_or("a head")?;
        let data = |name: &String| defs.font_data.get(name).ok_or("a face");
        assert_eq!(target(data(head)?), want, "{hinting:?}");
        assert!(!rest.is_empty(), "egui's own faces follow");
        for name in rest {
            assert_eq!(target(data(name)?), HintingTarget::default(), "{name}");
        }
        let (_, faces) = atlas
            .names()
            .chains()
            .first()
            .ok_or("the menu's own family")?;
        let own = faces.first().ok_or("its face")?;
        assert_eq!(target(&own.data), want, "{hinting:?}: the menu's face");
    }
    Ok(())
}

/// The `post` table's thickness of `bytes`' underline at `size`, rounded, at least 1 (K94).
fn post_thickness(bytes: &[u8], size: f32) -> Res<f32> {
    use skrifa::raw::TableProvider as _;
    let face = skrifa::FontRef::new(bytes)?;
    let units = f32::from(face.post()?.underline_thickness().to_i16());
    let per_em = f32::from(face.head()?.units_per_em());
    Ok((units * size / per_em).round().max(1.0))
}

/// Both lines of `atlas`'s styles of `scheme`: the base's, and the input scope's alike.
fn lines(atlas: &ThemeAtlas, scheme: egui::Theme) -> [Stroke; 2] {
    let styles = atlas.scheme(scheme);
    let of = |s: &egui::Style| {
        let ime = &s.visuals.ime_composition;
        [ime.active_underline_stroke, ime.inactive_underline_stroke]
    };
    let base = of(&styles.base);
    assert_eq!(of(styles.cell(Role::Input, RoleVariant::Normal)), base);
    base
}

/// K92 to K94: composed text has one solid line in the field's text colour, as thick as the
/// underline of the face the field's text is drawn in, rounded, at least 1; a face of its own for
/// the field's text is the one read. A colour and a thickness the theme states go first.
#[test]
fn the_composition_underline_is_the_texts_colour_and_the_faces_thickness() -> Res<()> {
    let sized = |family: &str, size: f32| -> Res<[ResolvedTheme; 4]> {
        let patch = ThemePatch::from_toml(&format!(
            "[[widgets.input.rules]]\nstates = []\ntext.size_px = {size:.1}\n{family}"
        ))?;
        Ok(schemes(&Theme::preset(Preset::KdeBreeze).with_patch(patch)))
    };
    let ubuntu = epaint_default_fonts::UBUNTU_LIGHT;
    let hack = epaint_default_fonts::HACK_REGULAR;
    let hack_text = "text.family = \"Hack\"\n";
    for (family, bytes, size, want) in [
        ("", ubuntu, 13.0, 1.0),
        ("", ubuntu, 45.0, 3.0),
        (hack_text, hack, 45.0, 2.0),
    ] {
        assert_eq!(post_thickness(bytes, size)?, want, "the premise");
        let themes = sized(family, size)?;
        let atlas = atlas(&themes, Some(plan(&themes[0])))?;
        for (scheme, r) in SCHEMES.into_iter().zip([&themes[0], &themes[2]]) {
            let text = r.input.text(WidgetState::NONE).color;
            let line = Stroke::new(want, to_color32(text));
            assert_eq!(lines(&atlas, scheme), [line; 2], "{size} {scheme:?}");
        }
    }
    let stated = themes(Preset::KdeBreeze, |r| {
        r.typography.composition_underline = Some(TextDecoration {
            kind: DecorationKind::Underline,
            color: Some(Color::from_srgb8(1, 2, 3, 255)),
            thickness: Some(2.5),
        });
    });
    let atlas = atlas(&stated, None)?;
    for scheme in SCHEMES {
        let line = Stroke::new(2.5, egui::Color32::from_rgb(1, 2, 3));
        assert_eq!(lines(&atlas, scheme), [line; 2]);
    }
    Ok(())
}

/// Without a plan the face is the head of egui's own `Proportional` chain.
#[test]
fn the_composition_underline_without_a_plan_is_eguis_faces() -> Res<()> {
    let breeze = themes(Preset::KdeBreeze, |_| {});
    let atlas = atlas(&breeze, None)?;
    let defs = FontDefinitions::default();
    let head = defs
        .families
        .get(&FontFamily::Proportional)
        .and_then(|chain| defs.font_data.get(chain.first()?))
        .ok_or("egui's own face")?;
    let field = atlas
        .scheme(egui::Theme::Light)
        .cell(Role::Input, RoleVariant::Normal);
    let size = TextStyle::Body.resolve(field).size;
    let want = post_thickness(head.bytes(), size * head.tweak.scale)?;
    let [active, _] = lines(&atlas, egui::Theme::Light);
    assert_eq!(active.width, want);
    Ok(())
}

/// A theme that states no line keeps egui's two; one that states `None` draws none; a kind egui
/// has no line for keeps egui's and is reported.
#[test]
fn composed_text_of_another_kind() -> Res<()> {
    let note = Note::Unmapped {
        path: "typography.composition_underline.kind",
    };
    for (kind, drawn, noted) in [
        (None, true, false),
        (Some(DecorationKind::None), false, false),
        (Some(DecorationKind::LineThrough), true, true),
        (Some(DecorationKind::WavyUnderline), true, true),
    ] {
        let atlas = match kind {
            None => {
                let adwaita = themes(Preset::Adwaita, |_| {});
                let stated = adwaita[0].typography.composition_underline;
                assert_eq!(stated, None, "the premise");
                atlas(&adwaita, None)?
            }
            Some(kind) => {
                let line = TextDecoration {
                    kind,
                    color: Some(Color::from_srgb8(1, 2, 3, 255)),
                    thickness: Some(2.5),
                };
                let breeze = themes(Preset::KdeBreeze, |r| {
                    r.typography.composition_underline = Some(line);
                });
                atlas(&breeze, None)?
            }
        };
        assert_eq!(atlas.notes().contains(&note), noted, "{kind:?}");
        for scheme in SCHEMES {
            let ime = scheme.default_style().visuals.ime_composition;
            let own = [ime.active_underline_stroke, ime.inactive_underline_stroke];
            let want = if drawn { own } else { [Stroke::NONE; 2] };
            assert_eq!(lines(&atlas, scheme), want, "{kind:?}");
        }
    }
    Ok(())
}
