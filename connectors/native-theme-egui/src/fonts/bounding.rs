//! The width KDE's Qt gives a text, `QFontMetrics::boundingRect(text).width()`, computed from the
//! face epaint draws it in (`docs/todo_v0.8.3_correct-values-facts/kde-more.md` K251; measured on
//! Qt 6.12.1 against 21 600 strings, the rule's description in
//! `scratch-keep/todo_v0.8.3_correct-values/kde-measure/text-bounding-width/RESULT.md`).
//!
//! All lengths are integers in 1/64 px (26.6 fixed point), each step rounded as FreeType and
//! HarfBuzz round it.

use egui::FontDefinitions;

/// One 26.6 pixel.
const PIXEL: i64 = 64;
/// Half a 26.6 pixel, added before a division by [`PIXEL`] rounds halves up.
const HALF_PIXEL: i64 = 32;
/// One in 16.16 fixed point.
const FIXED_ONE: i64 = 65_536;
/// Half of [`FIXED_ONE`], added before a division by it rounds halves up.
const FIXED_HALF: i64 = 32_768;
/// What FreeType's linear advance (16.16) is cut by to 26.6.
const LINEAR_TO_26_6: i64 = 1_024;

/// The width of `text` in `font` as Qt's `QFontMetrics::boundingRect` gives it, in whole
/// pixels (K251): the text shaped by epaint's own shaper in the face that heads `font`'s
/// family, at the pixel size Qt takes for it, `font.size` rounded to a whole pixel; each glyph
/// with an advance counts with its outline's control box widened to whole pixels, each after
/// the first starting at its pen rounded up to a whole pixel, the pens kept in 1/64 px from the
/// font-unit advances and kerning. Not its ink and not its advance: up to a few pixels off
/// either.
///
/// `None` where the rule was not measured or cannot be followed: no face heads the family, the
/// face does not parse or has variation axes it is drawn at a location of (`FontTweak::coords`;
/// a static face ignores them, as epaint does), a character
/// the face lacks (drawn in a fallback face, which Qt lays as a text item of its own), a size
/// that is not a positive number, or a glyph without metrics.
pub fn bounding_width(defs: &FontDefinitions, font: &egui::FontId, text: &str) -> Option<f32> {
    let name = defs.families.get(&font.family)?.first()?;
    let data = defs.font_data.get(name)?;
    let px = font.size.round();
    if !(px.is_finite() && px >= 1.0 && px <= f32::from(u16::MAX)) {
        return None;
    }
    // a whole number of pixels in u16's range, so the conversion is exact
    let px = i64::from(px as u16);
    let face = harfrust::Font::new(harfrust::font::Blob::from(data.font.clone()), data.index)?;
    if !(face.axes().is_empty() || data.tweak.coords.as_ref().is_empty()) {
        // a varied face: its outlines and advances move off the stated ones
        return None;
    }
    let units = i64::from(face.units_per_em());
    let scale = Scale::new(px, units)?;

    let mut buffer = harfrust::Buffer::new();
    buffer.push_str(text);
    buffer.guess_segment_properties();
    let shaper = harfrust::ShaperFont::new(&face);
    harfrust::shape(&shaper, &mut buffer, harfrust::ShapeOptions::new()).ok()?;

    let metrics = face.glyph_metrics();
    let (mut pen, mut left, mut right) = (0_i64, None::<i64>, 0_i64);
    for (info, position) in buffer.glyph_infos().iter().zip(buffer.glyph_positions()) {
        if info.glyph_id == 0 {
            // `.notdef`: a character the face lacks
            return None;
        }
        let glyph = harfrust::GlyphId::new(info.glyph_id);
        let advance = if position.x_advance == 0 {
            // a mark, which takes no room
            0
        } else {
            let own = font_units(metrics.h_advance(glyph))?;
            let kerning = i64::from(position.x_advance).checked_sub(own)?;
            scale.advance(own)?.checked_add(scale.shaped(kerning)?)?
        };
        if advance != 0 {
            let extents = metrics.extents(glyph)?;
            let x_min = font_units(extents.x_bearing)?;
            let x_max = font_units(extents.x_bearing + extents.width)?;
            let (low, high) = scale.whole_pixel_box(x_min, x_max)?;
            let at = pen.checked_add(scale.shaped(i64::from(position.x_offset))?)?;
            let start = at.checked_add(low.checked_mul(PIXEL)?)?;
            let end = ceil_pixel(at)?.checked_add(high.checked_mul(PIXEL)?)?;
            left = Some(left.map_or(start, |left| left.min(start)));
            right = right.max(end);
        }
        pen = pen.checked_add(advance)?;
    }
    let Some(left) = left else {
        return Some(0.0);
    };
    let width = right
        .checked_sub(left)?
        .checked_add(HALF_PIXEL)?
        .checked_div_euclid(PIXEL)?;
    // a text's width in pixels lies far inside f32's exact integers
    Some(width as f32)
}

/// The scales of one face at one pixel size, as FreeType and HarfBuzz under Qt take them.
#[derive(Clone, Copy, Debug)]
struct Scale {
    /// FreeType's `x_scale`, `DivFix(px * 64, units_per_em)` (16.16).
    x_scale: i64,
    /// HarfBuzz's scale under Qt, `floor(px * 64 * 65536 / units_per_em)`.
    shaper: i64,
}

impl Scale {
    fn new(px: i64, units: i64) -> Option<Self> {
        if units <= 0 {
            return None;
        }
        let size = px.checked_mul(PIXEL)?;
        Some(Self {
            x_scale: div_fix(size, units)?,
            shaper: size.checked_mul(FIXED_ONE)?.checked_div_euclid(units)?,
        })
    }

    /// A glyph's own advance of `units`, FreeType's linear advance cut to 1/64 px.
    fn advance(self, units: i64) -> Option<i64> {
        mul_div(units, self.x_scale, PIXEL)?.checked_div_euclid(LINEAR_TO_26_6)
    }

    /// A shaper's adjustment of `units` (kerning, an offset), scaled and rounded to 1/64 px as
    /// HarfBuzz does.
    fn shaped(self, units: i64) -> Option<i64> {
        units
            .checked_mul(self.shaper)?
            .checked_add(FIXED_HALF)?
            .checked_div_euclid(FIXED_ONE)
    }

    /// The control box from `x_min` to `x_max` font units, widened to whole pixels.
    fn whole_pixel_box(self, x_min: i64, x_max: i64) -> Option<(i64, i64)> {
        let low = mul_fix(x_min, self.x_scale)?.checked_div_euclid(PIXEL)?;
        let high = ceil_pixel(mul_fix(x_max, self.x_scale)?)?.checked_div_euclid(PIXEL)?;
        Some((low, high))
    }
}

/// `value`, a whole number of font units as a static face states it: a box edge (`i16`) or an
/// advance (`u16`); `None` for a fraction or a value beyond those types.
fn font_units(value: f32) -> Option<i64> {
    let whole = value.round();
    let stated = whole >= f32::from(i16::MIN) && whole <= f32::from(u16::MAX);
    if whole != value || !stated {
        return None;
    }
    // a whole number within i16's and u16's ranges, so the conversion is exact
    Some(whole as i64)
}

/// `value` (26.6) rounded up to a whole pixel.
fn ceil_pixel(value: i64) -> Option<i64> {
    let rest = value.checked_rem_euclid(PIXEL)?;
    if rest == 0 {
        Some(value)
    } else {
        value.checked_add(PIXEL.checked_sub(rest)?)
    }
}

/// `a * b / c` rounded half away from zero, FreeType's `FT_MulDiv`.
fn mul_div(a: i64, b: i64, c: i64) -> Option<i64> {
    let negative = (a < 0) != (b < 0);
    let product = a.checked_abs()?.checked_mul(b.checked_abs()?)?;
    let c = c.checked_abs()?;
    let quotient = product.checked_add(c.checked_div(2)?)?.checked_div(c)?;
    if negative {
        quotient.checked_neg()
    } else {
        Some(quotient)
    }
}

/// `a * b / 65536` rounded half away from zero, FreeType's `FT_MulFix`.
fn mul_fix(a: i64, b: i64) -> Option<i64> {
    mul_div(a, b, FIXED_ONE)
}

/// `a * 65536 / b` rounded half away from zero, FreeType's `FT_DivFix`.
fn div_fix(a: i64, b: i64) -> Option<i64> {
    mul_div(a, FIXED_ONE, b)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The rounding steps, each half away from zero as FreeType's, and the scales of a face of
    /// 1000 units at 13 px.
    #[test]
    fn the_fixed_point_steps_round_as_freetype() {
        assert_eq!(mul_div(3, 1, 2), Some(2));
        assert_eq!(mul_div(-3, 1, 2), Some(-2));
        assert_eq!(ceil_pixel(65), Some(128));
        assert_eq!(ceil_pixel(-65), Some(-64));
        assert_eq!(ceil_pixel(128), Some(128));
        let scale = Scale::new(13, 1000).map(|s| (s.x_scale, s.shaper));
        // DivFix(832, 1000) = round(54525.952); floor(832 * 65536 / 1000)
        assert_eq!(scale, Some((54_526, 54_525)));
        assert_eq!(Scale::new(13, 0).map(|s| s.x_scale), None);
    }

    /// K251's check: kde-breeze's body face from the system, where it is Noto Sans Regular as
    /// on the measured desktop, gives K250's six texts at 10 pt (13 px) the widths Qt 6.12.1
    /// gave them, "Echo" the worked example's 29 where its advance is 29.34. Another face was
    /// not measured: the widths are printed, not asserted.
    #[cfg(feature = "system-fonts")]
    #[test]
    fn kde_s_texts_are_as_wide_as_qt_measures_them() -> Result<(), Box<dyn std::error::Error>> {
        use native_theme::{Preset, Theme, ThemeContext};
        use skrifa::MetadataProvider as _;
        use skrifa::string::StringId;

        let t = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
        let (defs, _) = crate::font_definitions(&t, &crate::font_plan_from_system(&t));
        let font = egui::FontId::proportional(crate::font_size(&t));
        let name = defs
            .families
            .get(&font.family)
            .and_then(|chain| chain.first())
            .ok_or("no body face")?;
        let data = defs.font_data.get(name).ok_or("no body face's data")?;
        let face = skrifa::FontRef::from_index(data.bytes(), data.index)?;
        let named = |id| {
            let strings = face.localized_strings(id);
            strings.english_or_first().map(|s| s.to_string())
        };
        let (family, style) = (
            named(StringId::FAMILY_NAME),
            named(StringId::SUBFAMILY_NAME),
        );
        let texts = [
            ("H", 8.0),
            ("Echo", 29.0),
            ("Wide item", 62.0),
            ("A longer item, number 12", 156.0),
            ("Wolf", 30.0),
            ("jiffy", 24.0),
        ];
        let measured = family.as_deref() == Some("Noto Sans")
            && style.as_deref() == Some("Regular")
            && face.axes().is_empty();
        for (text, qt) in texts {
            let width = bounding_width(&defs, &font, text);
            if measured {
                assert_eq!(width, Some(qt), "{text:?} at {}", font.size);
            } else {
                println!("{family:?} {style:?}: {text:?} {width:?}, Noto Sans {qt}");
            }
        }
        Ok(())
    }

    /// An advance is cut, a kerning rounded; a box is widened outwards to whole pixels.
    #[test]
    fn advances_are_cut_and_boxes_widened() -> Result<(), &'static str> {
        let scale = Scale::new(13, 1000).ok_or("no scale")?;
        // 572 units at 13 px: 7.436 px, cut to 1/64
        assert_eq!(scale.advance(572), Some(475));
        assert_eq!(scale.shaped(-20), Some(-17));
        assert_eq!(scale.whole_pixel_box(-10, 500), Some((-1, 7)));
        Ok(())
    }
}
