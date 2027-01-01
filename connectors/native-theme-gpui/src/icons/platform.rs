//! The tables from a gpui-component [`IconName`] to the system sets' own
//! names: an SF Symbol, a glyph of Segoe Fluent Icons.

use gpui_component::IconName;

/// Map a gpui-component [`IconName`] to the name of an SF Symbol, for
/// [`native_theme::icons::SfSymbolsLoader::new`].
///
/// Every name is in SF Symbols of macOS 12 or older, by the availability list
/// SFSafeSymbols keeps of Apple's (`name_availability.plist`, read
/// 2027-01-01); those not in macOS 11 are marked. Where native-theme has a
/// role the name is an icon of ([`icon_name`](super::icon_name)), the symbol
/// is the role's own, but for the two side chevrons, whose roles' symbols
/// turn with the direction of the language, which gpui-component does by
/// choosing the other name, and for `Loader`, whose role has none.
///
/// Each entry has a confidence: exact where nothing is said, else `close`
/// (the same concept, a minor difference to the eye) or `approximate` (the
/// best match there is).
///
/// Covers all 108 gpui-component 1.2.0 `IconName` variants; a newer variant
/// returns `None`, and so does one SF Symbols has no symbol for: no other
/// set's icon stands in.
#[must_use]
pub fn sf_symbols_name_for_gpui_icon(icon: IconName) -> Option<&'static str> {
    Some(match icon {
        IconName::ALargeSmall => "textformat.size",
        IconName::ArrowDown => "arrow.down",
        IconName::ArrowLeft => "arrow.left",
        IconName::ArrowRight => "arrow.right",
        IconName::ArrowUp => "arrow.up",
        IconName::Asterisk => "asterisk", // macOS 12
        IconName::Ban => "nosign",
        IconName::Battery => "battery.0",
        IconName::BatteryCharging => "battery.100.bolt",
        IconName::BatteryFull => "battery.100",
        IconName::BatteryLow => "battery.25",
        IconName::BatteryMedium => "battery.50", // macOS 12
        // No battery with a warning.
        IconName::BatteryWarning => return None,
        IconName::Bell => "bell.fill",
        IconName::BookOpen => "book",
        // No robot.
        IconName::Bot => return None,
        IconName::Building2 => "building.2",
        IconName::Calendar => "calendar",
        IconName::CaseSensitive => "textformat",
        IconName::ChartPie => "chart.pie",
        IconName::Check => "checkmark",
        IconName::ChevronDown => "chevron.down",
        IconName::ChevronLeft => "chevron.left",
        IconName::ChevronRight => "chevron.right",
        IconName::ChevronsUpDown => "chevron.up.chevron.down",
        IconName::ChevronUp => "chevron.up",
        IconName::CircleAlert => "exclamationmark.circle",
        IconName::CircleCheck => "checkmark.circle.fill",
        IconName::CircleUser => "person.circle",
        IconName::CircleX => "xmark.circle.fill",
        IconName::Close => "xmark",
        IconName::Copy => "doc.on.doc",
        IconName::Cpu => "cpu",
        IconName::Dash => "minus",
        IconName::Delete => "trash",
        IconName::Ellipsis => "ellipsis",
        // The dots are in a row only.
        IconName::EllipsisVertical => return None,
        IconName::ExternalLink => "arrow.up.right.square",
        IconName::Eye => "eye",
        IconName::EyeOff => "eye.slash",
        IconName::File => "doc",
        IconName::FileText => "doc.text",
        IconName::Folder => "folder",
        IconName::FolderClosed => "folder",
        // No open folder.
        IconName::FolderOpen => return None,
        IconName::Frame => "square.dashed", // close
        IconName::GalleryVerticalEnd => "rectangle.stack",
        // SF Symbols has no other company's mark.
        IconName::Github => return None,
        IconName::Globe => "globe",
        IconName::HardDrive => "internaldrive",
        IconName::Heart => "heart",
        IconName::HeartOff => "heart.slash",
        IconName::Inbox => "tray",
        IconName::Info => "info.circle.fill",
        IconName::Inspector => "viewfinder", // close: the corners round a dot, Lucide's scan is the corners
        IconName::LayoutDashboard => "rectangle.3.group", // close; macOS 12
        // The rays of a standing spinner, which a Spinner turns; `LoaderCircle`
        // is a ring Lucide leaves open, close.
        IconName::Loader => "rays",
        IconName::LoaderCircle => "rays",
        IconName::Map => "map",
        IconName::Maximize => "arrow.up.left.and.arrow.down.right",
        IconName::MemoryStick => "memorychip",
        IconName::Menu => "line.horizontal.3",
        IconName::Mic => "mic",
        IconName::Minimize => "arrow.down.right.and.arrow.up.left",
        IconName::Minus => "minus",
        IconName::Moon => "moon",
        IconName::Network => "network",
        IconName::Palette => "paintpalette",
        IconName::PanelBottom => "rectangle.bottomthird.inset.filled", // macOS 12
        IconName::PanelBottomOpen => "rectangle.bottomthird.inset.filled", // close; macOS 12
        IconName::PanelLeft => "sidebar.left",
        IconName::PanelLeftClose => "sidebar.left", // close: one symbol shows and hides
        IconName::PanelLeftOpen => "sidebar.left",  // close
        IconName::PanelRight => "sidebar.right",
        IconName::PanelRightClose => "sidebar.right", // close
        IconName::PanelRightOpen => "sidebar.right",  // close
        IconName::Pause => "pause",
        IconName::Play => "play",
        IconName::Plus => "plus",
        IconName::Redo => "arrow.uturn.forward",
        IconName::Redo2 => "arrow.uturn.forward",
        IconName::RefreshCw => "arrow.clockwise",
        // No regular expression.
        IconName::Regex => return None,
        IconName::Replace => "arrow.2.squarepath", // approximate: two arrows round
        // No grip.
        IconName::ResizeCorner => return None,
        IconName::RotateCw => "arrow.clockwise",
        IconName::Search => "magnifyingglass",
        IconName::Settings => "gearshape",
        IconName::Settings2 => "slider.horizontal.3",
        IconName::SortAscending => "arrow.up", // close: the arrow without the lines
        IconName::SortDescending => "arrow.down", // close
        IconName::Square => "square",
        IconName::SquareTerminal => "terminal",
        IconName::Star => "star",
        IconName::StarFill => "star.fill",
        IconName::StarOff => "star.slash",
        IconName::Sun => "sun.max",
        IconName::ThumbsDown => "hand.thumbsdown",
        IconName::ThumbsUp => "hand.thumbsup",
        IconName::TriangleAlert => "exclamationmark.triangle.fill",
        IconName::Undo => "arrow.uturn.backward",
        IconName::Undo2 => "arrow.uturn.backward",
        IconName::User => "person.fill",
        IconName::WindowClose => "xmark",
        IconName::WindowMaximize => "arrow.up.left.and.arrow.down.right",
        IconName::WindowMinimize => "minus",
        IconName::WindowRestore => "arrow.down.right.and.arrow.up.left",
        IconName::WholeWord => "textformat.abc.dottedunderline", // close: letters over a line
        // An `IconName` newer than this table draws nothing from this set
        // rather than another set's glyph, as in the tables beside it.
        #[allow(unreachable_patterns)]
        _ => return None,
    })
}

/// Map a gpui-component [`IconName`] to a glyph of Segoe Fluent Icons, for
/// [`native_theme::icons::SegoeFluentLoader::new`]: a name native-theme knows,
/// else the glyph's code point (`"0xE70D"`), its name beside it, by
/// Microsoft's list of the font (*Segoe Fluent Icons font*, Microsoft Learn,
/// read 2027-01-01), each chosen by the list's picture of it.
///
/// Always a glyph of the font, never one of Windows' stock icons, which
/// native-theme gives some of its roles (`SIID_INFO`): those are pictures in
/// several colours, which gpui-component's one-colour mask does not carry.
///
/// Each entry has a confidence, as in [`sf_symbols_name_for_gpui_icon`].
///
/// Covers all 108 gpui-component 1.2.0 `IconName` variants; a newer variant
/// returns `None`, and so does one the font has no glyph for: no other set's
/// icon stands in.
#[must_use]
pub fn segoe_fluent_name_for_gpui_icon(icon: IconName) -> Option<&'static str> {
    Some(match icon {
        IconName::ALargeSmall => "0xE8E9", // FontSize
        IconName::ArrowDown => "Down",
        IconName::ArrowLeft => "Back",
        IconName::ArrowRight => "Forward",
        IconName::ArrowUp => "Up",
        IconName::Asterisk => "0xEA38",        // Asterisk
        IconName::Ban => "0xE733",             // Blocked
        IconName::Battery => "0xE850",         // Battery0
        IconName::BatteryCharging => "0xE85F", // BatteryCharging5
        IconName::BatteryFull => "0xE83F",     // Battery10
        IconName::BatteryLow => "0xE852",      // Battery2
        IconName::BatteryMedium => "0xE855",   // Battery5
        // No battery with a warning.
        IconName::BatteryWarning => return None,
        IconName::Bell => "Ringer",
        IconName::BookOpen => "0xE736",      // ReadingMode
        IconName::Bot => "0xE99A",           // Robot
        IconName::Building2 => "0xEC07",     // CityNext2
        IconName::Calendar => "0xE787",      // Calendar
        IconName::CaseSensitive => "0xE8D2", // Font, close: two capitals
        IconName::ChartPie => "0xEB05",      // PieSingle
        IconName::Check => "CheckMark",
        IconName::ChevronDown => "0xE70D",    // ChevronDown
        IconName::ChevronLeft => "0xE76B",    // ChevronLeft
        IconName::ChevronRight => "0xE76C",   // ChevronRight
        IconName::ChevronsUpDown => "0xEC8F", // ScrollUpDown
        IconName::ChevronUp => "0xE70E",      // ChevronUp
        IconName::CircleAlert => "0xE783",    // Error
        IconName::CircleCheck => "0xE930",    // Completed
        IconName::CircleUser => "0xE77B",     // Contact, close: the person without the circle
        IconName::CircleX => "0xEA39",        // ErrorBadge
        IconName::Close => "0xE711",          // Cancel
        IconName::Copy => "Copy",
        IconName::Cpu => "0xEEA1", // CPU
        IconName::Dash => "Remove",
        IconName::Delete => "Delete",
        IconName::Ellipsis => "0xE712", // More
        // The dots are in a row only.
        IconName::EllipsisVertical => return None,
        IconName::ExternalLink => "0xE8A7", // OpenInNewWindow
        IconName::Eye => "0xE890",          // View
        IconName::EyeOff => "0xED1A",       // Hide
        IconName::File => "0xE7C3",         // Page
        IconName::FileText => "0xE8A5",     // Document, close: a page without its lines
        IconName::Folder => "0xE8B7",       // Folder
        IconName::FolderClosed => "0xE8B7", // Folder
        IconName::FolderOpen => "0xE838",   // FolderOpen
        IconName::Frame => "0xEF20",        // Marquee, close
        // No stack of cards.
        IconName::GalleryVerticalEnd => return None,
        // The font has no other company's mark.
        IconName::Github => return None,
        IconName::Globe => "0xE774",     // Globe
        IconName::HardDrive => "0xEDA2", // HardDrive
        IconName::Heart => "0xEB51",     // Heart
        IconName::HeartOff => "0xEA92",  // HeartBroken, close: broken, not struck through
        // No inbox tray.
        IconName::Inbox => return None,
        IconName::Info => "0xE946",            // Info
        IconName::Inspector => "0xEE6F",       // GenericScan, close: the corners round lines
        IconName::LayoutDashboard => "0xF246", // ViewDashboard
        IconName::Loader => "0xF16A", // ProgressRingDots, close: the ring of dots Windows turns
        IconName::LoaderCircle => "0xF16A", // ProgressRingDots, close
        IconName::Map => "0xE800",    // Nav2DMapView
        IconName::Maximize => "0xE740", // FullScreen
        IconName::MemoryStick => "0xEEA0", // RAM
        IconName::Menu => "GlobalNavigationButton",
        IconName::Mic => "0xE720",      // Microphone
        IconName::Minimize => "0xE73F", // BackToWindow
        IconName::Minus => "Remove",
        IconName::Moon => "0xE708",            // QuietHours
        IconName::Network => "0xE968",         // Network, close: one machine on a line
        IconName::Palette => "0xE790",         // Color
        IconName::PanelBottom => "0xE90E",     // DockBottom
        IconName::PanelBottomOpen => "0xE90E", // DockBottom, close
        IconName::PanelLeft => "0xE90C",       // DockLeft
        IconName::PanelLeftClose => "0xEA49",  // ClosePaneMirrored: the pane's line at the left
        IconName::PanelLeftOpen => "0xEA5B",   // OpenPaneMirrored
        IconName::PanelRight => "0xE90D",      // DockRight
        IconName::PanelRightClose => "0xE89F", // ClosePane: the pane's line at the right
        IconName::PanelRightOpen => "0xE8A0",  // OpenPane
        IconName::Pause => "0xE769",           // Pause
        IconName::Play => "0xE768",            // Play
        IconName::Plus => "Add",
        IconName::Redo => "Redo",
        IconName::Redo2 => "Redo",
        IconName::RefreshCw => "Refresh",
        // No regular expression.
        IconName::Regex => return None,
        IconName::Replace => "0xE8AB", // Switch, approximate: two arrows
        IconName::ResizeCorner => "0xE788", // GripperResize, close: the corner's triangle
        IconName::RotateCw => "Refresh",
        IconName::Search => "Search",
        IconName::Settings => "Settings",
        IconName::Settings2 => "0xE9E9",      // Equalizer
        IconName::SortAscending => "Up",      // close: the arrow without the lines
        IconName::SortDescending => "Down",   // close
        IconName::Square => "0xE71A",         // Stop
        IconName::SquareTerminal => "0xE756", // CommandPrompt
        IconName::Star => "0xE734",           // FavoriteStar
        IconName::StarFill => "0xE735",       // FavoriteStarFill
        IconName::StarOff => "0xE8D9",        // Unfavorite
        IconName::Sun => "0xE706",            // Brightness
        IconName::ThumbsDown => "0xE8E0",     // Dislike
        IconName::ThumbsUp => "0xE8E1",       // Like
        IconName::TriangleAlert => "0xE7BA",  // Warning
        IconName::Undo => "Undo",
        IconName::Undo2 => "Undo",
        IconName::User => "0xE77B", // Contact
        IconName::WindowClose => "ChromeClose",
        IconName::WindowMaximize => "ChromeMaximize",
        IconName::WindowMinimize => "ChromeMinimize",
        IconName::WindowRestore => "ChromeRestore",
        IconName::WholeWord => "0xE8DC", // Underline, approximate: a letter over a line
        // An `IconName` newer than this table draws nothing from this set
        // rather than another set's glyph, as in the tables beside it.
        #[allow(unreachable_patterns)]
        _ => return None,
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::super::tests::{ALL_ICON_NAMES, same_variant, variant_name};
    use super::*;
    use native_theme::icons::{IconRole, IconSet, icon_name as role_name};

    /// The names each set has no icon for: a mapping lost, or a name given
    /// another set's icon, does not pass for one of them.
    const SF_SYMBOLS_GAPS: &[IconName] = &[
        IconName::BatteryWarning,
        IconName::Bot,
        IconName::EllipsisVertical,
        IconName::FolderOpen,
        IconName::Github,
        IconName::Regex,
        IconName::ResizeCorner,
    ];
    const SEGOE_FLUENT_GAPS: &[IconName] = &[
        IconName::BatteryWarning,
        IconName::EllipsisVertical,
        IconName::GalleryVerticalEnd,
        IconName::Github,
        IconName::Inbox,
        IconName::Regex,
    ];

    #[test]
    fn every_name_outside_the_gaps_is_mapped() {
        for icon in ALL_ICON_NAMES {
            for (set, name, gaps) in [
                (
                    "SF Symbols",
                    sf_symbols_name_for_gpui_icon(icon.clone()),
                    SF_SYMBOLS_GAPS,
                ),
                (
                    "Segoe Fluent",
                    segoe_fluent_name_for_gpui_icon(icon.clone()),
                    SEGOE_FLUENT_GAPS,
                ),
            ] {
                let gap = gaps.iter().any(|gap| same_variant(gap, icon));
                assert_eq!(
                    name.is_none(),
                    gap,
                    "{set}: {} is {name:?}",
                    variant_name(icon)
                );
            }
        }
    }

    /// A name that is an icon of one of native-theme's roles has the role's
    /// own symbol, or glyph, so the same thing looks the same drawn by either
    /// name; but for those listed: the chevrons, which are not the roles'
    /// arrows or turning chevrons, and, for Segoe, the roles of a stock icon
    /// in several colours and those of a message, a disc under a second
    /// picture there (`message_symbol_name`, windows.md E140).
    #[test]
    fn a_role_s_name_has_the_role_s_icon() {
        let differs = |icon: &IconName, listed: &[IconName]| {
            listed.iter().any(|other| same_variant(other, icon))
        };
        for role in IconRole::ALL.iter().copied() {
            let Some(icon) = super::super::icon_name(role) else {
                continue;
            };
            let sf = sf_symbols_name_for_gpui_icon(icon.clone());
            if !differs(
                &icon,
                &[
                    IconName::ChevronLeft,
                    IconName::ChevronRight,
                    IconName::Loader,
                ],
            ) {
                assert_eq!(sf, role_name(role, IconSet::SfSymbols), "{role:?}");
            }
            let segoe = segoe_fluent_name_for_gpui_icon(icon.clone());
            let of_role = role_name(role, IconSet::SegoeFluent);
            let glyph = of_role.is_some_and(|name| !name.contains('_'));
            let of_message = matches!(
                role,
                IconRole::MessageInfo
                    | IconRole::MessageWarning
                    | IconRole::MessageError
                    | IconRole::MessageSuccess
            );
            if glyph
                && !of_message
                && !differs(
                    &icon,
                    &[
                        IconName::ChevronDown,
                        IconName::ChevronLeft,
                        IconName::ChevronRight,
                        IconName::ChevronUp,
                        IconName::CircleCheck,
                    ],
                )
            {
                assert_eq!(segoe, of_role, "{role:?}");
            }
        }
    }

    /// No name is a stock icon, which a mask cannot carry, and a code point
    /// is written as native-theme reads one.
    #[test]
    fn every_segoe_name_is_a_glyph_of_the_font() {
        for icon in ALL_ICON_NAMES {
            let Some(name) = segoe_fluent_name_for_gpui_icon(icon.clone()) else {
                continue;
            };
            let glyph = match name.strip_prefix("0x") {
                Some(code) => u32::from_str_radix(code, 16)
                    .is_ok_and(|code| (0xE000..=0xF8FF).contains(&code)),
                None => name.chars().all(|c| c.is_ascii_alphabetic()),
            };
            assert!(glyph, "{}: {name}", variant_name(icon));
        }
    }

    /// The system has each symbol, and it is one a mask carries. Found only
    /// on the platform: elsewhere the loader gives nothing.
    #[cfg(all(
        target_os = "macos",
        feature = "system-icons",
        feature = "svg-rasterize"
    ))]
    #[test]
    fn every_sf_symbol_loads_on_macos() {
        loads_as_masks(IconSet::SfSymbols, sf_symbols_name_for_gpui_icon);
    }

    /// As on macOS, each glyph of the font.
    #[cfg(all(
        target_os = "windows",
        feature = "system-icons",
        feature = "svg-rasterize"
    ))]
    #[test]
    fn every_segoe_glyph_loads_on_windows() {
        loads_as_masks(IconSet::SegoeFluent, segoe_fluent_name_for_gpui_icon);
    }

    #[cfg(all(
        any(target_os = "macos", target_os = "windows"),
        feature = "system-icons",
        feature = "svg-rasterize"
    ))]
    fn loads_as_masks(set: IconSet, name_of: fn(IconName) -> Option<&'static str>) {
        use super::super::{IconUse, load_gpui_icon};
        let missing: Vec<String> = ALL_ICON_NAMES
            .iter()
            .filter_map(|icon| {
                let name = name_of(icon.clone())?;
                load_gpui_icon(icon.clone(), set, None, Some(32), None, IconUse::Mask)
                    .is_none()
                    .then(|| format!("{} ({name})", variant_name(icon)))
            })
            .collect();
        assert!(
            missing.is_empty(),
            "{set:?} gives a mask no icon for:\n  {}",
            missing.join("\n  ")
        );
    }
}
