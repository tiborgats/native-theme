//! The font iced can draw of a font asked for, worked out over iced's own
//! font database ([`crate::font`]).
//!
//! iced 0.14 draws text with cosmic-text 0.15, which takes a face only at
//! the weight asked for (`font/fallback/mod.rs:279-287`, `:299-303`,
//! `:446-456`) and in the style and stretch asked for (`attrs.rs:323-327`),
//! and fontdb 0.23 files a face at the one weight its OS/2 table states, a
//! variable font too (`lib.rs:1034-1037`, `:1161`). A weight or style its
//! family has no face of therefore falls through to the next fallback
//! family that has one: on macOS cosmic-text's fallback list puts the system
//! family, `.SF NS`, first and the monospace Menlo second
//! (`font/fallback/macos.rs:30-38`), so bold titles would be drawn in a
//! monospace bold. [`register_weight`] files the weights a variable face
//! covers; where none does, the text stays in its family at the nearest
//! face iced can ask for, one of its nine weights, chosen as fontdb's CSS
//! matching chooses (`lib.rs:1278-1336`).

use std::sync::PoisonError;

use iced_core::Font;
use iced_core::font::{Family, Stretch, Style, Weight};
use iced_widget::graphics::text::cosmic_text::{self, fontdb};

/// `asked` as iced can draw it, in the font database iced draws text from
/// (`iced_graphics::text::font_system`): of a family the database holds,
/// the weight asked for filed where a variable face of it covers that
/// weight ([`register_weight`]), and the style and the weight of the face
/// it draws, the nearest it holds ([`drawable_in`]). A family the database
/// holds only at weights iced cannot ask for is drawn in iced's generic
/// family ([`drawable_in`]). A font of a family the database does not hold,
/// or of a generic family, is `asked` as it is, but for "SF Mono"
/// ([`in_fixed_width`]).
pub(crate) fn drawable(asked: Font) -> Font {
    use cosmic_text::Fallback as _;
    let mut system = iced_widget::graphics::text::font_system()
        .write()
        .unwrap_or_else(PoisonError::into_inner);
    let fallbacks = cosmic_text::PlatformFallback.common_fallback();
    drawable_in(system.raw().db_mut(), fallbacks, asked, weight_axis)
}

/// [`drawable`] over the database `db` and the platform's common fallback
/// families `fallbacks`, a face's `wght` range read by `axis`
/// ([`weight_axis`] outside the tests): [`in_family`] where the family has
/// a face iced can draw; where the database holds the family at the width
/// asked for only at weights iced cannot ask for, iced's generic family,
/// which cosmic-text draws in its place: monospace for a monospaced family,
/// else sans-serif ([`in_sans_serif`]); as asked where it holds no face of
/// the family at that width, but for "SF Mono" ([`in_fixed_width`]).
pub(crate) fn drawable_in(
    db: &mut fontdb::Database,
    fallbacks: &[&'static str],
    asked: Font,
    axis: impl Fn(&fontdb::Database, fontdb::ID) -> Option<(f32, f32)>,
) -> Font {
    let Family::Name(family) = asked.family else {
        return asked;
    };
    if let Some(font) = in_family(db, family, asked, &axis) {
        return font;
    }
    let stretch = face_stretch(asked.stretch);
    let monospaced: Vec<bool> = db
        .faces()
        .filter(|face| {
            face.stretch == stretch && face.families.iter().any(|(held, _)| held == family)
        })
        .map(|face| face.monospaced)
        .collect();
    if monospaced.is_empty() {
        return in_fixed_width(db, fallbacks, family, asked, axis).unwrap_or(asked);
    }
    // cosmic-text takes a monospaced face at any weight, the nearest first
    // (`font/fallback/mod.rs:299-303`, `:375-413`): iced's generic
    // monospace keeps the weight and the style asked for.
    if monospaced.iter().all(|&mono| mono) {
        return Font {
            family: Family::Monospace,
            ..asked
        };
    }
    let sans_serif = db.family_name(&fontdb::Family::SansSerif).to_owned();
    let resolved = std::iter::once(sans_serif.as_str())
        .chain(fallbacks.iter().copied())
        .find(|name| {
            drawn_style(db, name, fontdb::Style::Normal, fontdb::Stretch::Normal).is_some()
        })
        .map(str::to_owned);
    in_sans_serif(db, resolved.as_deref(), asked, axis)
}

/// `asked` of macOS's system monospaced font, `family`, which the macOS
/// themes state as "SF Mono" and no font database of a macOS without the
/// developer tools holds (the picture run 52654195293 on macOS 26.7.3): in
/// the first common fallback family whose faces are all monospaced, Menlo
/// on macOS. cosmic-text's own fallback may end in a proportional face.
/// `None` for any other family, or where no fallback is monospaced.
fn in_fixed_width(
    db: &mut fontdb::Database,
    fallbacks: &[&'static str],
    family: &str,
    asked: Font,
    axis: impl Fn(&fontdb::Database, fontdb::ID) -> Option<(f32, f32)>,
) -> Option<Font> {
    if !native_theme::fonts::is_macos_system_mono_family(family) {
        return None;
    }
    let held = |name: &str| {
        let mut faces = db
            .faces()
            .filter(|face| face.families.iter().any(|(held, _)| held == name))
            .peekable();
        faces.peek().is_some() && faces.all(|face| face.monospaced)
    };
    let name = fallbacks.iter().copied().find(|name| held(name))?;
    let asked = Font {
        family: Family::Name(name),
        ..asked
    };
    in_family(db, name, asked, axis)
}

/// `asked` drawn from `family`'s faces: in the family's style nearest the
/// one asked for ([`drawn_style`]), at the weight of its face nearest the
/// one asked for that iced can ask for ([`nearest_weight`]), after filing
/// the weight asked for in that style where a variable face covers it;
/// `None` where the family has no face iced can draw at the width asked
/// for.
fn in_family(
    db: &mut fontdb::Database,
    family: &str,
    asked: Font,
    axis: impl Fn(&fontdb::Database, fontdb::ID) -> Option<(f32, f32)>,
) -> Option<Font> {
    let wanted = face_style(asked.style);
    let stretch = face_stretch(asked.stretch);
    let weight = css_weight(asked.weight);
    let filed_in = drawn_style(db, family, wanted, stretch).unwrap_or(wanted);
    register_weight(db, family, filed_in, stretch, weight, axis);
    let style = drawn_style(db, family, wanted, stretch)?;
    let held: Vec<u16> = faces_of(db, family, style, stretch)
        .map(|face| face.weight.0)
        .filter(|&held| askable(held))
        .collect();
    Some(Font {
        weight: nearest_weight(weight, &held).map_or(asked.weight, crate::to_iced_weight),
        style: iced_style(style),
        ..asked
    })
}

/// `asked`, of a family the database holds only at weights iced cannot ask
/// for, in iced's generic sans-serif family, which cosmic-text draws in
/// place of the family and resolves to the database's sans-serif family
/// (`font/system.rs:158-160`) or, where the database holds no face of that
/// it can draw, to the first common fallback family it holds: `resolved`,
/// whose faces decide the style and the weight ([`in_family`]); as asked
/// where it holds none.
fn in_sans_serif(
    db: &mut fontdb::Database,
    resolved: Option<&str>,
    asked: Font,
    axis: impl Fn(&fontdb::Database, fontdb::ID) -> Option<(f32, f32)>,
) -> Font {
    let generic = Font {
        family: Family::SansSerif,
        ..asked
    };
    resolved
        .and_then(|family| in_family(db, family, generic, axis))
        .map_or(generic, |font| Font {
            family: Family::SansSerif,
            ..font
        })
}

/// The CSS weight iced asks cosmic-text for at one of its nine weights
/// (`iced_graphics` `text.rs:278-290`).
fn css_weight(weight: Weight) -> u16 {
    use cosmic_text::Weight as Css;
    match weight {
        Weight::Thin => Css::THIN.0,
        Weight::ExtraLight => Css::EXTRA_LIGHT.0,
        Weight::Light => Css::LIGHT.0,
        Weight::Normal => Css::NORMAL.0,
        Weight::Medium => Css::MEDIUM.0,
        Weight::Semibold => Css::SEMIBOLD.0,
        Weight::Bold => Css::BOLD.0,
        Weight::ExtraBold => Css::EXTRA_BOLD.0,
        Weight::Black => Css::BLACK.0,
    }
}

/// The style fontdb files a face at for the style iced asks for
/// (`iced_graphics` `text.rs:306-312`, cosmic-text's `Style` being
/// fontdb's).
fn face_style(style: Style) -> fontdb::Style {
    match style {
        Style::Normal => fontdb::Style::Normal,
        Style::Italic => fontdb::Style::Italic,
        Style::Oblique => fontdb::Style::Oblique,
    }
}

/// The style iced asks for to draw faces fontdb files at `style`.
fn iced_style(style: fontdb::Style) -> Style {
    match style {
        fontdb::Style::Normal => Style::Normal,
        fontdb::Style::Italic => Style::Italic,
        fontdb::Style::Oblique => Style::Oblique,
    }
}

/// The stretch fontdb files a face at for the stretch iced asks for
/// (`iced_graphics` `text.rs:292-304`).
fn face_stretch(stretch: Stretch) -> fontdb::Stretch {
    match stretch {
        Stretch::UltraCondensed => fontdb::Stretch::UltraCondensed,
        Stretch::ExtraCondensed => fontdb::Stretch::ExtraCondensed,
        Stretch::Condensed => fontdb::Stretch::Condensed,
        Stretch::SemiCondensed => fontdb::Stretch::SemiCondensed,
        Stretch::Normal => fontdb::Stretch::Normal,
        Stretch::SemiExpanded => fontdb::Stretch::SemiExpanded,
        Stretch::Expanded => fontdb::Stretch::Expanded,
        Stretch::ExtraExpanded => fontdb::Stretch::ExtraExpanded,
        Stretch::UltraExpanded => fontdb::Stretch::UltraExpanded,
    }
}

/// The style text in `wanted` is drawn in from `family`'s faces at
/// `stretch`: the first of CSS's order for it that the family has a face of
/// at a weight iced can ask for — italic, oblique, upright for italic;
/// oblique, italic, upright for oblique; upright, oblique, italic for
/// upright (fontdb 0.23 `lib.rs:1264-1268`, native-theme's
/// `fonts::select_face`) — or `None` where it has none.
fn drawn_style(
    db: &fontdb::Database,
    family: &str,
    wanted: fontdb::Style,
    stretch: fontdb::Stretch,
) -> Option<fontdb::Style> {
    use fontdb::Style::{Italic, Normal, Oblique};
    let order = match wanted {
        Italic => [Italic, Oblique, Normal],
        Oblique => [Oblique, Italic, Normal],
        Normal => [Normal, Oblique, Italic],
    };
    order
        .into_iter()
        .find(|&style| faces_of(db, family, style, stretch).any(|face| askable(face.weight.0)))
}

/// Whether iced can ask cosmic-text for the CSS `weight`: whether it is one
/// of iced's nine.
fn askable(weight: u16) -> bool {
    css_weight(crate::to_iced_weight(weight)) == weight
}

/// The faces of `family` in `style` at `stretch`: the only ones cosmic-text
/// matches text that asks for that style and stretch against
/// (`attrs.rs:323-327`).
fn faces_of<'a>(
    db: &'a fontdb::Database,
    family: &'a str,
    style: fontdb::Style,
    stretch: fontdb::Stretch,
) -> impl Iterator<Item = &'a fontdb::FaceInfo> + 'a {
    db.faces().filter(move |face| {
        face.style == style
            && face.stretch == stretch
            && face.families.iter().any(|(held, _)| held == family)
    })
}

/// The weight CSS font matching takes from `held` for `asked`, as fontdb
/// implements it (`lib.rs:1278-1336`): the weight itself; for 400, 500 and
/// for 500, 400 first; up to 500, the nearest lighter weight, else the
/// nearest heavier; above 500, the nearest heavier, else the nearest
/// lighter.
fn nearest_weight(asked: u16, held: &[u16]) -> Option<u16> {
    let has = |weight: u16| held.contains(&weight);
    let lighter = || held.iter().copied().filter(|&w| w < asked).max();
    let heavier = || held.iter().copied().filter(|&w| w > asked).min();
    let normal = cosmic_text::Weight::NORMAL.0;
    let medium = cosmic_text::Weight::MEDIUM.0;
    if has(asked) {
        Some(asked)
    } else if asked == normal && has(medium) {
        Some(medium)
    } else if asked == medium && has(normal) {
        Some(normal)
    } else if asked <= medium {
        lighter().or_else(heavier)
    } else {
        heavier().or_else(lighter)
    }
}

/// The range of a face's `wght` axis, where its font varies in weight.
pub(crate) fn weight_axis(db: &fontdb::Database, id: fontdb::ID) -> Option<(f32, f32)> {
    use cosmic_text::skrifa::MetadataProvider as _;
    db.with_face_data(id, |data, index| {
        let font = cosmic_text::skrifa::FontRef::from_index(data, index).ok()?;
        let axis = font
            .axes()
            .get_by_tag(cosmic_text::skrifa::Tag::new(b"wght"))?;
        Some((axis.min_value(), axis.max_value()))
    })
    .flatten()
}

/// Files a face of `family` in `style` at `stretch` at the CSS `weight`
/// where the family has none but a variable face of it in that style
/// covers that weight on its `wght` axis: a copy of that face's entry at
/// `weight`, over the same font data. Returns whether it filed one.
///
/// cosmic-text 0.15 matches only the weight fontdb filed a face at, but it
/// draws the face it matched at the weight asked for: it shapes with the
/// font's `wght` axis set to it (`font/mod.rs:139-142`) and rasterises each
/// glyph, which carries the text's weight (`shape.rs:231`, `:528`), with
/// the axis set to it too (`swash.rs:20-40`), so the filed face draws the
/// platform's own font at the true weight. cosmic-text 0.19 matches a
/// variable face this way itself (`variable_weight_match`,
/// `font/system.rs:38-44`). `axis` reads a face's `wght` range,
/// [`weight_axis`] outside the tests.
pub(crate) fn register_weight(
    db: &mut fontdb::Database,
    family: &str,
    style: fontdb::Style,
    stretch: fontdb::Stretch,
    weight: u16,
    axis: impl Fn(&fontdb::Database, fontdb::ID) -> Option<(f32, f32)>,
) -> bool {
    if faces_of(db, family, style, stretch).any(|face| face.weight.0 == weight) {
        return false;
    }
    let wanted = f32::from(weight);
    let variable = faces_of(db, family, style, stretch)
        .find(|face| axis(db, face.id).is_some_and(|(min, max)| min <= wanted && wanted <= max))
        .cloned();
    match variable {
        Some(mut face) => {
            face.weight = fontdb::Weight(weight);
            db.push_face_info(face);
            true
        }
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const UPRIGHT: fontdb::Style = fontdb::Style::Normal;
    const NORMAL_WIDTH: fontdb::Stretch = fontdb::Stretch::Normal;

    /// Files a face of `family` in `style` at the CSS `weight` and
    /// `stretch`, carrying no data: choosing one reads only what fontdb
    /// files about it.
    fn push_face(
        db: &mut fontdb::Database,
        family: &str,
        weight: u16,
        style: fontdb::Style,
        stretch: fontdb::Stretch,
    ) {
        db.push_face_info(face(family, weight, style, stretch));
    }

    /// The entry [`push_face`] files, not monospaced.
    fn face(
        family: &str,
        weight: u16,
        style: fontdb::Style,
        stretch: fontdb::Stretch,
    ) -> fontdb::FaceInfo {
        fontdb::FaceInfo {
            id: fontdb::ID::dummy(),
            source: fontdb::Source::Binary(std::sync::Arc::new(Vec::<u8>::new())),
            index: 0,
            families: vec![(family.to_string(), fontdb::Language::English_UnitedStates)],
            post_script_name: format!("{family}-{weight}"),
            style,
            weight: fontdb::Weight(weight),
            stretch,
            monospaced: false,
        }
    }

    /// A database of upright, normal-width faces, each a family at a CSS
    /// weight.
    fn database(faces: &[(&str, u16)]) -> fontdb::Database {
        let mut db = fontdb::Database::new();
        for &(family, weight) in faces {
            push_face(&mut db, family, weight, UPRIGHT, NORMAL_WIDTH);
        }
        db
    }

    /// The upright font asked for `family` at the CSS `weight`.
    fn asked(family: &'static str, weight: u16) -> Font {
        Font {
            family: Family::Name(family),
            weight: crate::to_iced_weight(weight),
            ..Font::DEFAULT
        }
    }

    /// No face is variable.
    fn no_axis(_: &fontdb::Database, _: fontdb::ID) -> Option<(f32, f32)> {
        None
    }

    /// Every face varies from 100 to 900.
    fn full_axis(_: &fontdb::Database, _: fontdb::ID) -> Option<(f32, f32)> {
        Some((100.0, 900.0))
    }

    /// A family the database holds is drawn in, at the theme's weight
    /// where the family has a face of it.
    #[test]
    fn a_held_family_keeps_the_theme_family_and_weight() {
        let mut db = database(&[("Theme Sans", 400), ("Theme Sans", 700)]);
        let font = drawable_in(&mut db, &[], asked("Theme Sans", 700), no_axis);
        assert_eq!(
            (font.family, font.weight),
            (Family::Name("Theme Sans"), Weight::Bold)
        );
    }

    /// A weight the family has no face of is drawn at the family's nearest
    /// one, never in a later fallback family that has it: that is how
    /// macOS's system family lost its bold to Menlo Bold.
    #[test]
    fn a_weight_the_family_lacks_stays_in_the_family() {
        let mut db = database(&[("Theme Sans", 400), ("Mono Fallback", 700)]);
        let font = drawable_in(&mut db, &[], asked("Theme Sans", 700), no_axis);
        assert_eq!(
            (font.family, font.weight),
            (Family::Name("Theme Sans"), Weight::Normal)
        );
    }

    /// An italic font is drawn in its family's italic face where the
    /// database holds one, at the weight asked for in that style, and an
    /// oblique one in its oblique face.
    #[test]
    fn an_italic_font_is_drawn_in_the_italic_face() {
        let mut db = database(&[("Theme Sans", 400), ("Theme Sans", 700)]);
        push_face(
            &mut db,
            "Theme Sans",
            700,
            fontdb::Style::Italic,
            NORMAL_WIDTH,
        );
        push_face(
            &mut db,
            "Theme Sans",
            400,
            fontdb::Style::Oblique,
            NORMAL_WIDTH,
        );
        let italic = Font {
            style: Style::Italic,
            ..asked("Theme Sans", 700)
        };
        let font = drawable_in(&mut db, &[], italic, no_axis);
        assert_eq!(
            (font.family, font.weight, font.style),
            (Family::Name("Theme Sans"), Weight::Bold, Style::Italic)
        );
        let oblique = Font {
            style: Style::Oblique,
            ..asked("Theme Sans", 400)
        };
        let font = drawable_in(&mut db, &[], oblique, no_axis);
        assert_eq!((font.weight, font.style), (Weight::Normal, Style::Oblique));
    }

    /// A style the family has no face of is drawn in the family's nearest
    /// one in CSS's order: an italic font of a family with an oblique face
    /// is drawn oblique, and one with upright faces alone upright, at the
    /// nearest weight among the faces of that style.
    #[test]
    fn a_style_the_family_lacks_stays_in_the_family() {
        let mut db = database(&[("Theme Sans", 400), ("Theme Sans", 700)]);
        push_face(
            &mut db,
            "Fallback Sans",
            700,
            fontdb::Style::Italic,
            NORMAL_WIDTH,
        );
        let italic = Font {
            style: Style::Italic,
            ..asked("Theme Sans", 700)
        };
        let font = drawable_in(&mut db, &[], italic, no_axis);
        assert_eq!(
            (font.family, font.weight, font.style),
            (Family::Name("Theme Sans"), Weight::Bold, Style::Normal)
        );
        push_face(
            &mut db,
            "Theme Sans",
            400,
            fontdb::Style::Oblique,
            NORMAL_WIDTH,
        );
        let font = drawable_in(&mut db, &[], italic, no_axis);
        assert_eq!(
            (font.family, font.weight, font.style),
            (Family::Name("Theme Sans"), Weight::Normal, Style::Oblique)
        );
    }

    /// A weight between iced's nine is asked for at the nearest of them, and
    /// a face iced cannot ask for, at a weight between them, is passed over
    /// for the nearest face it can.
    #[test]
    fn weights_are_ones_iced_can_ask_for() {
        let mut db = database(&[("Theme Sans", 400), ("Theme Sans", 700)]);
        let font = drawable_in(&mut db, &[], asked("Theme Sans", 350), no_axis);
        assert_eq!(font.weight, Weight::Normal);

        let mut db = database(&[("Theme Sans", 350), ("Theme Sans", 600)]);
        let font = drawable_in(&mut db, &[], asked("Theme Sans", 400), no_axis);
        assert_eq!(font.weight, Weight::Semibold);
    }

    /// A variable face whose `wght` axis covers a weight its family has no
    /// face of gains one at that weight, over the same font data, and the
    /// font is drawn at it.
    #[test]
    fn a_variable_face_gains_the_weights_its_axis_covers() {
        let mut db = database(&[("Theme Sans", 400)]);
        let font = drawable_in(&mut db, &[], asked("Theme Sans", 700), full_axis);
        assert_eq!(
            (font.family, font.weight),
            (Family::Name("Theme Sans"), Weight::Bold)
        );
        let sources: Vec<_> = faces_of(&db, "Theme Sans", UPRIGHT, NORMAL_WIDTH)
            .map(|face| (face.post_script_name.as_str(), face.index, face.weight.0))
            .collect();
        assert_eq!(
            sources,
            [("Theme Sans-400", 0, 400), ("Theme Sans-400", 0, 700)]
        );
        assert!(
            !register_weight(&mut db, "Theme Sans", UPRIGHT, NORMAL_WIDTH, 700, full_axis),
            "a weight held is filed again"
        );
    }

    /// An axis that stops short of the weight files nothing, and the text
    /// stays at the family's nearest face.
    #[test]
    fn an_axis_short_of_the_weight_files_nothing() {
        let mut db = database(&[("Theme Sans", 400)]);
        let filed = register_weight(&mut db, "Theme Sans", UPRIGHT, NORMAL_WIDTH, 700, |_, _| {
            Some((400.0, 600.0))
        });
        assert!(!filed, "a face was filed beyond the axis");
        assert_eq!(
            faces_of(&db, "Theme Sans", UPRIGHT, NORMAL_WIDTH).count(),
            1
        );
    }

    /// A static font files nothing: the axis is read from real font data,
    /// the Fira Sans Regular that `iced_test` has iced bundle (`iced_graphics`
    /// `text.rs:111-113`), which parses as a font and has no `wght` axis.
    #[test]
    fn a_static_face_files_nothing() -> Result<(), String> {
        let data = iced_widget::graphics::text::FIRA_SANS_REGULAR;
        cosmic_text::skrifa::FontRef::new(data).map_err(|e| format!("not a font: {e:?}"))?;
        let mut db = fontdb::Database::new();
        db.load_font_data(data.to_vec());
        let family = db
            .faces()
            .next()
            .and_then(|face| face.families.first())
            .map(|(name, _)| name.clone())
            .ok_or("the fixture holds no named face")?;
        let weights = |db: &fontdb::Database| -> Vec<u16> {
            faces_of(db, &family, UPRIGHT, NORMAL_WIDTH)
                .map(|face| face.weight.0)
                .collect()
        };
        let before = weights(&db);
        assert!(
            !before.contains(&700),
            "the fixture already has a bold face"
        );
        let filed = register_weight(&mut db, &family, UPRIGHT, NORMAL_WIDTH, 700, weight_axis);
        assert!(!filed, "a static face gained a weight");
        assert_eq!(weights(&db), before);
        Ok(())
    }

    /// A family the database holds only at weights iced cannot ask for is
    /// drawn in iced's generic sans-serif family, at the nearest weight of
    /// the family that resolves to: the database's sans-serif family where
    /// it holds it, else the first fallback family it holds. A variable face
    /// of the theme's family that covers the weight asked for is filed
    /// first and drawn.
    #[test]
    fn a_family_held_only_between_iced_weights_is_drawn_in_the_generic_one() {
        let fallbacks = ["System Sans"];
        let mut db = database(&[("Theme Sans", 350), ("System Sans", 400)]);
        let font = drawable_in(&mut db, &fallbacks, asked("Theme Sans", 700), no_axis);
        assert_eq!(
            (font.family, font.weight),
            (Family::SansSerif, Weight::Normal)
        );

        let mut db = database(&[
            ("Theme Sans", 350),
            ("Generic Sans", 400),
            ("Generic Sans", 700),
            ("System Sans", 400),
        ]);
        db.set_sans_serif_family("Generic Sans");
        let font = drawable_in(&mut db, &fallbacks, asked("Theme Sans", 700), no_axis);
        assert_eq!(
            (font.family, font.weight),
            (Family::SansSerif, Weight::Bold)
        );

        let mut db = database(&[("Theme Sans", 350)]);
        let font = drawable_in(&mut db, &fallbacks, asked("Theme Sans", 700), full_axis);
        assert_eq!(
            (font.family, font.weight),
            (Family::Name("Theme Sans"), Weight::Bold)
        );
    }

    /// A monospaced family held only at weights iced cannot ask for is
    /// drawn in iced's generic monospace family at the weight asked for:
    /// cosmic-text takes a monospaced face at any weight, the nearest first.
    #[test]
    fn a_monospaced_family_held_between_iced_weights_keeps_its_weight() {
        let mut db = fontdb::Database::new();
        db.push_face_info(fontdb::FaceInfo {
            monospaced: true,
            ..face("Theme Mono", 350, UPRIGHT, NORMAL_WIDTH)
        });
        let font = drawable_in(&mut db, &[], asked("Theme Mono", 700), no_axis);
        assert_eq!(
            (font.family, font.weight),
            (Family::Monospace, Weight::Bold)
        );
    }

    /// "SF Mono", the macOS themes' monospaced font, where the database does
    /// not hold it is drawn in the first fallback family that is monospaced,
    /// not in a proportional one before it; held, in itself; any other
    /// family the database lacks is asked for as it is.
    #[test]
    fn a_missing_sf_mono_is_drawn_in_the_monospaced_fallback() {
        let fallbacks = [".SF NS", "Menlo"];
        let mut db = database(&[(".SF NS", 400)]);
        for weight in [400, 700] {
            db.push_face_info(fontdb::FaceInfo {
                monospaced: true,
                ..face("Menlo", weight, UPRIGHT, NORMAL_WIDTH)
            });
        }
        for (weight, drawn) in [(400, Weight::Normal), (700, Weight::Bold)] {
            let font = drawable_in(&mut db, &fallbacks, asked("SF Mono", weight), no_axis);
            assert_eq!((font.family, font.weight), (Family::Name("Menlo"), drawn));
        }
        let other = asked("Missing Sans", 400);
        assert_eq!(drawable_in(&mut db, &fallbacks, other, no_axis), other);
        push_face(&mut db, "SF Mono", 400, UPRIGHT, NORMAL_WIDTH);
        let own = asked("SF Mono", 400);
        assert_eq!(drawable_in(&mut db, &fallbacks, own, no_axis), own);
    }

    /// A family the database holds at no face of the width asked for is
    /// drawn as asked, not in the generic family, also where its faces of
    /// another width lie only between iced's weights.
    #[test]
    fn a_family_held_at_another_width_alone_is_drawn_as_asked() {
        let fallbacks = ["System Sans"];
        for weight in [400, 350] {
            let mut db = database(&[("Theme Sans", weight), ("System Sans", 400)]);
            let condensed = Font {
                stretch: Stretch::UltraCondensed,
                ..asked("Theme Sans", 400)
            };
            assert_eq!(
                drawable_in(&mut db, &fallbacks, condensed, no_axis),
                condensed,
                "{weight}"
            );
        }
    }

    /// A family the database does not hold, and a generic family, are
    /// drawn as asked, and nothing is filed.
    #[test]
    fn an_absent_or_generic_family_is_drawn_as_asked() {
        let mut db = database(&[("System Sans", 400)]);
        let absent = asked("Absent Sans", 700);
        assert_eq!(drawable_in(&mut db, &[], absent, full_axis), absent);
        let generic = Font {
            family: Family::SansSerif,
            ..absent
        };
        assert_eq!(drawable_in(&mut db, &[], generic, full_axis), generic);
        assert_eq!(db.faces().count(), 1);
    }

    /// A font that asks for a width is drawn from the faces of that width:
    /// a family whose only bold face is condensed draws a normal-width bold
    /// at its normal-width weight, and a condensed bold in its bold.
    #[test]
    fn the_faces_of_the_width_asked_for() {
        let mut db = database(&[("Theme Sans", 400)]);
        push_face(
            &mut db,
            "Theme Sans",
            700,
            UPRIGHT,
            fontdb::Stretch::Condensed,
        );
        let font = drawable_in(&mut db, &[], asked("Theme Sans", 700), no_axis);
        assert_eq!(font.weight, Weight::Normal);
        let condensed = Font {
            stretch: Stretch::Condensed,
            ..asked("Theme Sans", 700)
        };
        let font = drawable_in(&mut db, &[], condensed, no_axis);
        assert_eq!(
            (font.weight, font.stretch),
            (Weight::Bold, Stretch::Condensed)
        );
    }
}
