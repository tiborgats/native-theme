//! GNOME's nine accents: their names in gsettings, their colours, and which
//! of them libadwaita shows for a portal's free colour (gnome.md 4.2, 4.3).

use crate::Color;
use crate::platform::adw_standalone::oklab_hue_and_chroma;

/// One of GNOME's nine accents.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Accent {
    Blue,
    Teal,
    Green,
    Yellow,
    Orange,
    Red,
    Pink,
    Purple,
    Slate,
}

impl Accent {
    /// The nine, in the order of the gsettings enum.
    pub(crate) const ALL: [Self; 9] = [
        Self::Blue,
        Self::Teal,
        Self::Green,
        Self::Yellow,
        Self::Orange,
        Self::Red,
        Self::Pink,
        Self::Purple,
        Self::Slate,
    ];

    /// Its value in gsettings' `org.gnome.desktop.interface accent-color`
    /// (gnome.md 4.3).
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Blue => "blue",
            Self::Teal => "teal",
            Self::Green => "green",
            Self::Yellow => "yellow",
            Self::Orange => "orange",
            Self::Red => "red",
            Self::Pink => "pink",
            Self::Purple => "purple",
            Self::Slate => "slate",
        }
    }

    /// Its colour, libadwaita's `accent_bg_color` of it (measured/gnome-rows.md
    /// GN-72).
    pub(crate) fn color(self) -> Color {
        let (r, g, b) = match self {
            Self::Blue => (0x35, 0x84, 0xe4),
            Self::Teal => (0x21, 0x90, 0xa4),
            Self::Green => (0x3a, 0x94, 0x4a),
            Self::Yellow => (0xc8, 0x88, 0x00),
            Self::Orange => (0xed, 0x5b, 0x00),
            Self::Red => (0xe6, 0x2d, 0x42),
            Self::Pink => (0xd5, 0x61, 0x99),
            Self::Purple => (0x91, 0x41, 0xac),
            Self::Slate => (0x6f, 0x83, 0x96),
        };
        Color::from_srgb8(r, g, b, u8::MAX)
    }

    /// The accent gsettings names `name`; `None` for any other word.
    pub(crate) fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|accent| accent.name() == name)
    }

    /// The accent libadwaita shows for the portal's colour `c` (gnome.md 4.2:
    /// one of the nine by the OKLCh hue, slate for a colour with little
    /// chroma): that of the hue's sector ([`SECTORS`]), slate below
    /// [`SLATE_CHROMA`].
    pub(crate) fn shown_for(c: Color) -> Self {
        let (hue, chroma) = oklab_hue_and_chroma([c.r, c.g, c.b]);
        if chroma.is_nan() || chroma < SLATE_CHROMA {
            return Self::Slate;
        }
        SECTORS
            .iter()
            .rev()
            .find(|(from, _)| hue >= *from)
            .map_or(Self::Pink, |(_, accent)| *accent)
    }
}

/// Where the sector of each accent's hue begins, in degrees of the OKLCh
/// hue, rising; below the first is the last's, which goes through 0.
///
/// Each bound is the middle between the nearest two measured hues that gave
/// the two accents (measured/gnome-rows.md GN-72: a ring of 24 hues and the
/// pure colours, sent through the portal; the nine themselves; gnome.md 4.2's
/// #3daee9, blue): a hue between those two may fall on the other side, which
/// no row measured. The hues nearest each: pink 355.0 and red 11.5; red 29.2
/// and orange 38.5; orange 61.7 and yellow 75.6; yellow 109.8 and green
/// 123.1; green 171.4 and teal 194.8; teal 225.0 and blue 236.0; blue 272.2
/// and purple 285.8; purple 340.2 and pink 352.2. The accent with the
/// nearest hue is not it: three of the ring's colours contradict that.
const SECTORS: [(f32, Accent); 8] = [
    (3.3, Accent::Red),
    (33.9, Accent::Orange),
    (68.7, Accent::Yellow),
    (116.4, Accent::Green),
    (183.1, Accent::Teal),
    (230.5, Accent::Blue),
    (279.0, Accent::Purple),
    (346.2, Accent::Pink),
];

/// The OKLCh chroma below which a colour is shown as slate: the middle
/// between slate's own (0.037) and the least of the others', teal's (0.098);
/// GN-72's greys, black and white are slate.
const SLATE_CHROMA: f32 = 0.067;

#[cfg(test)]
mod tests;
