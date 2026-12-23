//! The ascent and descent KDE's Qt takes from a face's `hhea` and OS/2 tables (kde-more.md
//! K175), one reading for the KDE reader's line metrics and for the mnemonic line's figures.

/// `fsSelection`'s `USE_TYPO_METRICS` bit.
const USE_TYPO_METRICS: u16 = 0x80;

/// An ascent above the baseline and a descent below it, in font units, and the line gap beside
/// them: `hhea`'s `lineGap` or OS/2's `sTypoLineGap`, 0 with OS/2's win pair.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct LinePair {
    /// The ascent, positive above the baseline.
    pub(crate) ascent: i32,
    /// The descent, positive below the baseline.
    pub(crate) descent: i32,
    /// The line gap.
    pub(crate) line_gap: i32,
}

impl LinePair {
    /// The pair, where it is not 0 and 0.
    fn taken(ascent: i32, descent: i32, line_gap: i32) -> Option<Self> {
        (ascent != 0 || descent != 0).then_some(Self {
            ascent,
            descent,
            line_gap,
        })
    }

    /// Whether the ascent and the descent sum to more than 0, as Qt takes a pair.
    pub(crate) fn holds(&self) -> bool {
        self.ascent.saturating_add(self.descent) > 0
    }
}

/// `hhea`'s ascender and descender and its line gap, where the table has 10 bytes and the pair
/// is not 0 and 0.
pub(crate) fn hhea_pair(hhea: Option<&[u8]>) -> Option<LinePair> {
    let hhea = hhea.filter(|table| table.len() >= 10)?;
    LinePair::taken(
        be_i16(hhea, 4)?,
        be_i16(hhea, 6)?.saturating_neg(),
        be_i16(hhea, 8)?,
    )
}

/// OS/2's typo ascender and descender and its typo line gap, where the table has 78 bytes and
/// the pair is not 0 and 0.
pub(crate) fn typo_pair(os2: Option<&[u8]>) -> Option<LinePair> {
    let os2 = os2.filter(|table| table.len() >= 78)?;
    LinePair::taken(
        be_i16(os2, 68)?,
        be_i16(os2, 70)?.saturating_neg(),
        be_i16(os2, 72)?,
    )
}

/// Whether OS/2's `fsSelection` has `USE_TYPO_METRICS` (bit 7).
pub(crate) fn uses_typo(os2: &[u8]) -> bool {
    be_u16(os2, 62).is_some_and(|flags| flags & USE_TYPO_METRICS != 0)
}

/// The pair Qt takes from OS/2 where the table has 78 bytes: its typo pair where `fsSelection`
/// has `USE_TYPO_METRICS`, else its win ascent and descent with no line gap; each only where it
/// is not 0 and 0.
pub(crate) fn os2_pair(os2: Option<&[u8]>) -> Option<LinePair> {
    let os2 = os2.filter(|table| table.len() >= 78)?;
    if uses_typo(os2) {
        typo_pair(Some(os2))
    } else {
        LinePair::taken(i32::from(be_u16(os2, 74)?), i32::from(be_u16(os2, 76)?), 0)
    }
}

/// The pair Qt takes for a face without embedded bitmaps: OS/2's ([`os2_pair`]), else `hhea`'s
/// ([`hhea_pair`]), where it sums to more than 0.
pub(crate) fn outline_pair(hhea: Option<&[u8]>, os2: Option<&[u8]>) -> Option<LinePair> {
    os2_pair(os2)
        .or_else(|| hhea_pair(hhea))
        .filter(LinePair::holds)
}

/// Whether `hhea`'s ascender and descender are 0 and 0, the table having 10 bytes.
#[cfg(all(
    target_os = "linux",
    feature = "kde",
    any(test, feature = "system-fonts")
))]
pub(crate) fn hhea_is_zero(hhea: Option<&[u8]>) -> bool {
    hhea.filter(|table| table.len() >= 10)
        .is_some_and(|table| be_i16(table, 4) == Some(0) && be_i16(table, 6) == Some(0))
}

/// The big-endian `u16` at `at` in `table`.
pub(crate) fn be_u16(table: &[u8], at: usize) -> Option<u16> {
    let bytes = table.get(at..at.checked_add(2)?)?;
    Some(u16::from_be_bytes(bytes.try_into().ok()?))
}

/// The big-endian `i16` at `at` in `table`, widened.
fn be_i16(table: &[u8], at: usize) -> Option<i32> {
    be_u16(table, at).map(|value| i32::from(i16::from_be_bytes(value.to_be_bytes())))
}
