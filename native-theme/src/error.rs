//! The model's error type.

use std::fmt;

/// Coarse category of an [`Error`], returned by [`Error::kind`], for broad
/// dispatch without matching every variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ErrorKind {
    /// A platform reader or watcher is unavailable or failed, or a needed
    /// Cargo feature is off.
    Platform,
    /// Text that names or states something could not be parsed: a colour
    /// literal, a preset or palette name, or invalid TOML syntax (feature
    /// `toml`).
    Parse,
    /// A theme was read but its content is not valid.
    Validation,
    /// A file could not be read.
    Io,
}

/// Errors returned by fallible `native-theme` operations.
///
/// Use [`Error::kind`] for coarse category dispatch without matching every
/// variant. This enum is `#[non_exhaustive]` so new variants can be added
/// without breaking callers.
#[derive(Debug)]
#[non_exhaustive]
pub enum Error {
    /// A Cargo feature the call needs is not enabled.
    FeatureDisabled {
        /// The feature's name.
        feature: &'static str,
        /// What the feature is needed for.
        needed_for: &'static str,
    },
    /// The current platform is not supported, or its version is not (macOS
    /// below 11).
    PlatformUnsupported {
        /// The platform's identifier, as `std::env::consts::OS` gives it.
        platform: &'static str,
    },
    /// A platform reader failed.
    ReaderFailed {
        /// The reader's name.
        reader: &'static str,
        /// What failed.
        message: String,
    },
    /// Theme-change watching is not available.
    WatchUnavailable {
        /// Why watching is unavailable.
        reason: String,
    },
    /// The system refused to give a window's title bar a scheme.
    TitleBar {
        /// The `HRESULT` Windows returned, below 0 as every failure.
        hresult: i32,
        /// The system's text for it.
        reason: String,
    },
    /// No bundled preset has this name.
    UnknownPreset {
        /// The requested name.
        name: String,
    },
    /// No bundled palette has this name.
    UnknownPalette {
        /// The requested name.
        name: String,
    },
    /// The text is not one of the colour literal forms.
    InvalidColor {
        /// The text that was given.
        input: String,
    },
    /// A theme's content is not valid.
    InvalidTheme {
        /// Where in the theme the invalid value lies.
        path: String,
        /// What is wrong with it.
        reason: String,
    },
    /// The text is not TOML. Exists with the `toml` feature only.
    #[cfg(feature = "toml")]
    Toml(toml::de::Error),
    /// A file could not be read.
    Io(std::io::Error),
}

/// `Result` with the model's [`Error`].
pub type Result<T> = std::result::Result<T, Error>;

impl Error {
    /// The coarse category of this error:
    ///
    /// - [`ErrorKind::Platform`] — `FeatureDisabled`, `PlatformUnsupported`,
    ///   `ReaderFailed`, `WatchUnavailable`, `TitleBar`
    /// - [`ErrorKind::Parse`] — `UnknownPreset`, `UnknownPalette`,
    ///   `InvalidColor`, `Toml` (feature `toml`)
    /// - [`ErrorKind::Validation`] — `InvalidTheme`
    /// - [`ErrorKind::Io`] — `Io`
    #[must_use]
    pub fn kind(&self) -> ErrorKind {
        match self {
            Error::FeatureDisabled { .. }
            | Error::PlatformUnsupported { .. }
            | Error::ReaderFailed { .. }
            | Error::WatchUnavailable { .. }
            | Error::TitleBar { .. } => ErrorKind::Platform,
            Error::UnknownPreset { .. }
            | Error::UnknownPalette { .. }
            | Error::InvalidColor { .. } => ErrorKind::Parse,
            Error::InvalidTheme { .. } => ErrorKind::Validation,
            #[cfg(feature = "toml")]
            Error::Toml(_) => ErrorKind::Parse,
            Error::Io(_) => ErrorKind::Io,
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::FeatureDisabled {
                feature,
                needed_for,
            } => write!(f, "feature \"{feature}\" is required for {needed_for}"),
            Error::PlatformUnsupported { platform } => {
                write!(f, "platform not supported: {platform}")
            }
            Error::ReaderFailed { reader, message } => {
                write!(f, "{reader} reader failed: {message}")
            }
            Error::WatchUnavailable { reason } => {
                write!(f, "theme watching unavailable: {reason}")
            }
            Error::TitleBar { hresult, reason } => {
                write!(
                    f,
                    "the title bar's scheme was not set: {reason} ({hresult:#010x})"
                )
            }
            Error::UnknownPreset { name } => write!(f, "unknown preset \"{name}\""),
            Error::UnknownPalette { name } => write!(f, "unknown palette \"{name}\""),
            Error::InvalidColor { input } => write!(f, "not a colour: \"{input}\""),
            Error::InvalidTheme { path, reason } => {
                write!(f, "invalid theme value {path}: {reason}")
            }
            #[cfg(feature = "toml")]
            Error::Toml(err) => write!(f, "not TOML: {err}"),
            Error::Io(err) => write!(f, "I/O error: {err}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Io(err) => Some(err),
            #[cfg(feature = "toml")]
            Error::Toml(err) => Some(err),
            _ => None,
        }
    }
}

impl From<std::io::Error> for Error {
    fn from(err: std::io::Error) -> Self {
        Error::Io(err)
    }
}

#[cfg(feature = "toml")]
impl From<toml::de::Error> for Error {
    fn from(err: toml::de::Error) -> Self {
        Error::Toml(err)
    }
}

/// Declares the reader-name consts and, for the test, the list of them all.
macro_rules! reader_names {
    ($($(#[$meta:meta])* $name:ident = $value:literal;)*) => {
        $($(#[$meta])* pub(crate) const $name: &str = $value;)*

        /// Every name declared above, for the test that keeps them one style.
        #[cfg(test)]
        pub(crate) const ALL: &[&str] = &[$($value),*];
    };
}

/// The `reader` name of every [`Error::ReaderFailed`] outside the theme
/// readers, lowercase kebab-case.
pub(crate) mod reader_names {
    reader_names! {
        #[cfg_attr(not(all(target_os = "windows", feature = "windows")), allow(dead_code))]
        WINDOWS = "windows";
        #[cfg_attr(not(all(target_os = "macos", feature = "macos")), allow(dead_code))]
        MACOS = "macos";
        ICON_THEME = "icon-theme";
        #[cfg_attr(not(feature = "svg-rasterize"), allow(dead_code))]
        SVG_RASTERIZER = "svg-rasterizer";
        SVG_GRAY = "svg-gray";
        SVG_LIGHTENED = "svg-lightened";
        #[cfg_attr(
            not(all(feature = "watch", feature = "kde", target_os = "linux")),
            allow(dead_code)
        )]
        KDE_WATCHER = "kde-watcher";
        #[cfg_attr(
            not(all(feature = "watch", feature = "portal", target_os = "linux")),
            allow(dead_code)
        )]
        GNOME_WATCHER = "gnome-watcher";
        #[cfg_attr(
            not(all(feature = "watch", feature = "portal", target_os = "linux")),
            allow(dead_code)
        )]
        DESKTOP_WATCHER = "desktop-watcher";
        #[cfg_attr(
            not(all(feature = "watch", feature = "windows", target_os = "windows")),
            allow(dead_code)
        )]
        WINDOWS_WATCHER = "windows-watcher";
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reader_names_are_lowercase_kebab_case_and_unique() {
        for name in reader_names::ALL {
            assert!(
                !name.is_empty()
                    && !name.starts_with('-')
                    && !name.ends_with('-')
                    && name
                        .chars()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'),
                "{name:?} is not lowercase kebab-case"
            );
        }
        let mut sorted = reader_names::ALL.to_vec();
        sorted.sort_unstable();
        assert!(sorted.windows(2).all(|w| w[0] != w[1]), "duplicate name");
    }

    #[test]
    fn kinds_and_messages() {
        let color = Error::InvalidColor {
            input: "#zz".to_owned(),
        };
        assert_eq!(color.kind(), ErrorKind::Parse);
        assert_eq!(color.to_string(), "not a colour: \"#zz\"");
        let io = Error::from(std::io::Error::other("gone"));
        assert_eq!(io.kind(), ErrorKind::Io);
        assert!(std::error::Error::source(&io).is_some());
        let theme = Error::InvalidTheme {
            path: "button.face".to_owned(),
            reason: "negative".to_owned(),
        };
        assert_eq!(theme.kind(), ErrorKind::Validation);
        // E_HANDLE, 0x80070006.
        let title_bar = Error::TitleBar {
            hresult: -2_147_024_890,
            reason: "The handle is invalid.".to_owned(),
        };
        assert_eq!(title_bar.kind(), ErrorKind::Platform);
        assert_eq!(
            title_bar.to_string(),
            "the title bar's scheme was not set: The handle is invalid. (0x80070006)"
        );
        assert_eq!(
            Error::PlatformUnsupported { platform: "plan9" }.kind(),
            ErrorKind::Platform
        );
        assert_eq!(
            Error::UnknownPalette {
                name: "x".to_owned()
            }
            .kind(),
            ErrorKind::Parse
        );
    }
}
