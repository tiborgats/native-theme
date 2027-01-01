use super::*;

/// The opaque colour `0xRRGGBB`.
fn hex(rgb: u32) -> Color {
    let [_, r, g, b] = rgb.to_be_bytes();
    Color::from_srgb8(r, g, b, u8::MAX)
}

/// Each of the nine is found by its name and shown for its own colour, so
/// that on GNOME, whose portal sends exactly these, nothing changes; any
/// other word names none.
#[test]
fn each_of_the_nine_is_itself() {
    for accent in Accent::ALL {
        assert_eq!(Accent::named(accent.name()), Some(accent));
        assert_eq!(Accent::shown_for(accent.color()), accent);
    }
    for word in ["", "Blue", "default", "mauve"] {
        assert_eq!(Accent::named(word), None, "{word:?}");
    }
}

/// Every colour GN-72 sent through the portal gives the accent libadwaita
/// showed for it: the ring of 24 hues at saturation 0.75 and value 0.85, the
/// pure colours, black, grey and white; and Breeze's blue gives blue
/// (gnome.md 4.2). By the accent with the nearest hue, the ring's hues 30,
/// 255 and 315 fail.
#[test]
fn a_free_colour_is_shown_as_the_accent_measured_for_it() {
    let ring = [
        (0xd9_3636, Accent::Red),
        (0xd9_5f36, Accent::Orange),
        (0xd9_8736, Accent::Orange),
        (0xd9_b036, Accent::Yellow),
        (0xd9_d936, Accent::Yellow),
        (0xb0_d936, Accent::Green),
        (0x87_d936, Accent::Green),
        (0x5f_d936, Accent::Green),
        (0x36_d936, Accent::Green),
        (0x36_d95f, Accent::Green),
        (0x36_d987, Accent::Green),
        (0x36_d9b0, Accent::Green),
        (0x36_d9d9, Accent::Teal),
        (0x36_b0d9, Accent::Teal),
        (0x36_87d9, Accent::Blue),
        (0x36_5fd9, Accent::Blue),
        (0x36_36d9, Accent::Blue),
        (0x5f_36d9, Accent::Purple),
        (0x87_36d9, Accent::Purple),
        (0xb0_36d9, Accent::Purple),
        (0xd9_36d9, Accent::Purple),
        (0xd9_36b0, Accent::Purple),
        (0xd9_3687, Accent::Pink),
        (0xd9_365f, Accent::Red),
    ];
    let pure = [
        (0xff_0000, Accent::Red),
        (0x00_ff00, Accent::Green),
        (0x00_00ff, Accent::Blue),
        (0xff_ff00, Accent::Yellow),
        (0x00_ffff, Accent::Teal),
        (0xff_00ff, Accent::Purple),
        (0x00_0000, Accent::Slate),
        (0x80_8080, Accent::Slate),
        (0xff_ffff, Accent::Slate),
        (0x3d_aee9, Accent::Blue),
    ];
    for (rgb, accent) in ring.into_iter().chain(pure) {
        assert_eq!(Accent::shown_for(hex(rgb)), accent, "{rgb:06x}");
    }
}
