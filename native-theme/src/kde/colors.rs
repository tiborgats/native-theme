// KDE color group parsing: the colour and boolean reads of a kdeglobals INI.

use crate::next::Color;

/// Look up a color key from a KDE INI section and parse it as RGB.
pub(crate) fn get_color(ini: &configparser::ini::Ini, section: &str, key: &str) -> Option<Color> {
    let value = ini.get(section, key)?;
    super::parse_rgb(&value).map(Color::from)
}

/// A `kdeglobals` boolean: `true` or `false`, trimmed and in any ASCII case;
/// any other value, or none, is `None`. Breeze's schemes write these two
/// forms; KConfig's whole boolean syntax was not read, so no other form is
/// accepted.
pub(crate) fn kconfig_bool(value: Option<String>) -> Option<bool> {
    let value = value?;
    let value = value.trim();
    if value.eq_ignore_ascii_case("true") {
        Some(true)
    } else if value.eq_ignore_ascii_case("false") {
        Some(false)
    } else {
        None
    }
}
