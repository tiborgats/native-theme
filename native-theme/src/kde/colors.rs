// KDE color group parsing: the colour and boolean reads of a kdeglobals INI.

use crate::Color;

/// Look up a color key from a KDE INI section and parse it as RGB.
pub(crate) fn get_color(ini: &configparser::ini::Ini, section: &str, key: &str) -> Option<Color> {
    let value = ini.get(section, key)?;
    super::parse_rgb(&value).map(Color::from)
}

/// A KConfig boolean as `KConfigGroup::readEntry` converts it: false where
/// the value, trimmed, is `false`, `no`, `off` or `0` in any case, true for
/// every other value, an empty one included; `None` where the key has no
/// value (kconfiggroup.cpp `convertToQVariant`, `QMetaType::Bool`, at kconfig
/// v6.33.0).
pub(crate) fn kconfig_bool(value: Option<String>) -> Option<bool> {
    let value = value?;
    let value = value.trim();
    Some(
        !["false", "no", "off", "0"]
            .iter()
            .any(|negative| value.eq_ignore_ascii_case(negative)),
    )
}
