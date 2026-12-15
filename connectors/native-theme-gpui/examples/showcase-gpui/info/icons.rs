//! What the Icons page's icons report about themselves (showcase-app spec §3.4).
//!
//! Each icon is its own instance: the set it came from, the name that set
//! gives it, and whether the set has it at all. A set that has none says so
//! and shows the placeholder -- no other set's icon stands in for it.

use gpui::Hsla;
use gpui_component::theme::Theme;

use super::chrome::chrome_icon_note;
use super::{WidgetInfo, claim, px_text};
use crate::demo::{ANIMATED_ICON_SIZE, AnimatedKind, ICON_CELL_SIZE, IconDrawn, IconSizeContext};
use crate::support::ChromeIcon;

/// `c` as the colour an SVG recoloured with it is painted in: the connector
/// writes it into the SVG as `#rrggbb`, which has no alpha
/// (native-theme-gpui icons.rs, `to_image_source` and `to_rgba`).
fn opaque(c: Hsla) -> Hsla {
    Hsla { a: 1., ..c }
}

/// The name under an icon: a Label, text_xs.
fn name_label(info: WidgetInfo, t: &Theme) -> WidgetInfo {
    info.color(claim(
        "name",
        "foreground",
        t.foreground,
        "gpui-component/label.rs:244",
    ))
}

/// What an icon of a gallery is drawn as, and what that paints.
fn drawn(info: WidgetInfo, t: &Theme, set: &str, drawn: IconDrawn, fg: Hsla) -> WidgetInfo {
    match drawn {
        IconDrawn::Builtin => info
            // No colour of its own: the Icon takes the text colour it
            // inherits (icon.rs:253, :303), which the showcase sets on its
            // window.
            .color(claim(
                "icon, inherited foreground",
                "foreground",
                t.foreground,
                "showcase",
            ))
            .not_themeable(
                "color",
                "the inherited text colour unless text_color() sets one (icon.rs, Icon::into_svg)",
            )
            .not_themeable("SVG shapes", "107 in gpui_component::IconName, a compatibility subset: gpui_kit_assets::IconName carries the whole Lucide catalogue (icon.rs, component_icon_names)")
            .instance(
                "size",
                "Medium: size_4, a rem (icon.rs, Icon::into_svg)",
            ),
        IconDrawn::Bundled => info
            .color(claim("icon", "foreground", opaque(fg), "showcase"))
            .not_themeable(
                "icon pixels",
                "the set's own SVG, bundled with native-theme, recoloured by the showcase with foreground, opaque: the connector writes the colour over the SVG's currentColor or black with native-theme's colouriser (native-theme/icons.rs, colorize_monochrome_svg)",
            )
            .instance(
                "size",
                format!("{}px, the showcase's own", px_text(ICON_CELL_SIZE.as_f32())),
            ),
        IconDrawn::System => info
            .not_themeable("icon pixels", "the icon theme's own files. A symbolic SVG is rasterised with the platform's font colour, which the showcase passes to the loader; a raster or multi-colour icon keeps the colours it ships with (showcase-gpui/support.rs, load_all_icons)")
            .instance(
                "size",
                format!("{}px, the showcase's own", px_text(ICON_CELL_SIZE.as_f32())),
            ),
        IconDrawn::Missing | IconDrawn::Unreadable => info
            .color(claim(
                "missing-icon placeholder",
                "skeleton",
                t.skeleton,
                "showcase",
            ))
            .config("placeholder radius", format!("radius: {}px", t.radius.as_f32()))
            .instance(
                "size",
                format!("{}px, the showcase's own", px_text(ICON_CELL_SIZE.as_f32())),
            ),
    }
    .instance(
        "resolved",
        match drawn {
            IconDrawn::Builtin | IconDrawn::Bundled | IconDrawn::System => {
                format!("Some: {set} has it")
            }
            IconDrawn::Missing => format!(
                "None: {set} has no icon for it, and no other icon theme's icon stands in -- the cell shows the placeholder"
            ),
            IconDrawn::Unreadable => format!(
                "Some: {set} has it, but it did not convert to an image (native-theme-gpui/icons.rs, to_image_source), so the cell shows the placeholder"
            ),
        },
    )
}

/// The space between the cells of the Icons page's icon grids, which is
/// `ICON_GRID_GAP`.
fn grid_gap(t: &Theme) -> String {
    format!(
        "{} between the cells, ICON_GRID_GAP, the showcase's own choice rather than a platform's: the theme states no icon grid, and the cells are a gallery's, not a row of widgets for layout.widget_gap to space (unstated-sizes spec §3.1)",
        super::rems_text(crate::pages::ICON_GRID_GAP, t)
    )
}

/// The padding of an Icons page gallery cell and the space between its icon
/// and its name, which are `ICON_CELL_PADDING` and `ICON_CELL_GAP`.
fn cell_spacing(t: &Theme) -> String {
    format!(
        "{} round the cell, ICON_CELL_PADDING, and {} between its icon and its name, ICON_CELL_GAP: the showcase's own choices rather than a platform's, as the theme states no icon grid, and a cell is a gallery's, not a widget (unstated-sizes spec §3.1)",
        super::rems_text(crate::demo::ICON_CELL_PADDING, t),
        super::rems_text(crate::demo::ICON_CELL_GAP, t)
    )
}

/// The row of the alerts' four icons drawn by the connector's
/// `WidgetIcons::icon` at 16, 22 and 32 px (0.8.3 spec, the gpui part, G11:
/// L46, L48, 493), in the installed theme's icons.
#[cfg(feature = "svg-rasterize")]
pub fn widget_icon_row(t: &Theme) -> WidgetInfo {
    WidgetInfo::new("WidgetIcon")
        .variant("Info, CircleCheck, TriangleAlert, CircleX at 16, 22 and 32 px")
        .color(claim(
            "a mask's colour",
            "foreground",
            t.foreground,
            "gpui-component/theme/mod.rs, ThemeColor::foreground",
        ))
        .config(
            "set",
            "icons.set and icons.theme of the installed theme, as the widget icons are told them (native-theme-gpui/icons/widget.rs, ThemeIcons::from)",
        )
        .config(
            "colours",
            "a freedesktop icon's current-color-scheme style sheet in colors.window.foreground, colors.window.background, colors.selection.background, colors.selection.foreground, colors.accent.fill, colors.success.standalone, colors.warning.standalone and colors.error.standalone (native-theme icons.rs, IconColors::from_theme), where the icon theme follows the colour scheme",
        )
        .instance(
            "lookup",
            "each name looked up at the size it is drawn at, logical, in one colour first and its -symbolic form first: a mask in the text colour; else any icon the set has, rasterized at the size times the window's scale, in its own colours; a raster file on a scaled display looked up again at the device size (native-theme-gpui/icons/widget.rs, WidgetIcons::icon)",
        )
        .not_themeable(
            "sizes",
            "16, 22 and 32 px: the sizes Breeze's status icons are drawn at, the showcase's choice for the row",
        )
}

/// A cell of the Native Theme Icons grid: native-theme's icon for `role` in
/// `set`, which calls it `name` where the showcase knows the name. Where
/// the set is gpui-component's own (`builtin`), `name` is the asset of the
/// IconName the connector maps the role to.
pub fn role_icon(
    t: &Theme,
    role: &str,
    set: &str,
    builtin: bool,
    name: Option<&str>,
    icon: IconDrawn,
    fg: Hsla,
) -> WidgetInfo {
    let info = WidgetInfo::new("IconRole").variant(role);
    let info = drawn(name_label(info, t), t, set, icon, fg)
        .not_themeable(
            "geometry",
            "none: no geometry:: builder applies to an icon grid",
        )
        .not_themeable("cell spacing", cell_spacing(t))
        .not_themeable("grid gap", grid_gap(t))
        .instance("icon theme", set.to_string());
    match (builtin, name) {
        (true, Some(name)) => info.instance(
            "icon",
            format!("gpui-component's own, {name}: the IconName the connector maps the role to (native-theme-gpui/icons.rs, icon_name)"),
        ),
        (true, None) => info.instance(
            "icon",
            "none: the connector maps the role to no IconName of gpui-component's (native-theme-gpui/icons.rs, icon_name)",
        ),
        (false, Some(name)) => info.instance("icon name", name.to_string()),
        (false, None) => info.instance(
            "icon name",
            format!("none: native-theme names no icon for the role in {set}"),
        ),
    }
}

/// A cell of the gpui-component Icons grid: the icon `set` gives gpui-component's
/// IconName `name`, found by the connector's table, or, where `by_role` (SF
/// Symbols and Segoe Fluent), by `role` where one maps to it.
pub fn gpui_icon(
    t: &Theme,
    name: &str,
    role: Option<&str>,
    by_role: bool,
    set: &str,
    icon: IconDrawn,
    fg: Hsla,
) -> WidgetInfo {
    let info = WidgetInfo::new("IconName").variant(name);
    let info = drawn(name_label(info, t), t, set, icon, fg)
        .not_themeable(
            "geometry",
            "none: no geometry:: builder applies to an icon grid",
        )
        .not_themeable("cell spacing", cell_spacing(t))
        .not_themeable("grid gap", grid_gap(t))
        .instance("icon theme", set.to_string());
    match (icon, role) {
        (IconDrawn::Builtin, _) => info.instance(
            "lookup",
            "none: gpui-component draws its own icon for the name, from the application's assets (icon.rs, Icon::into_svg)",
        ),
        (_, Some(role)) if by_role => info.instance(
            "lookup",
            format!("by IconRole::{role}, the role the showcase maps the name to (showcase-gpui/support.rs, role_for_gpui_icon): the connector has no table from a name to an SF Symbol or a Segoe glyph"),
        ),
        (_, None) if by_role => info.instance(
            "lookup",
            "none: SF Symbols and Segoe Fluent are known by role only, and no role maps to this name",
        ),
        _ => info.instance(
            "lookup",
            "by name: the set's name for it in the connector's table (native-theme-gpui/icons.rs, load_gpui_icon), in a freedesktop theme each of the icon's names in turn, in that theme only (native-theme-gpui/icons.rs, freedesktop_name_candidates), at the page's size, and any icon the set has; the chrome and the samples draw a name that has a role by the role first",
        ),
    }
}

/// An animated icon of `set`, of `kind`, drawn while gpui's `reduce_motion`
/// is as given. A frame animation's frames are recoloured with `fg` where
/// the set is `bundled`.
pub fn animated_icon(
    t: &Theme,
    set: &str,
    kind: AnimatedKind,
    bundled: bool,
    fg: Hsla,
    reduce_motion: bool,
) -> WidgetInfo {
    let info = WidgetInfo::new("Animated icon");
    let info = match kind {
        AnimatedKind::Frames { count, duration_ms } => {
            let info = info.variant(format!("{set}, frames"));
            let info = if bundled {
                info.color(claim("frames", "foreground", opaque(fg), "showcase"))
                    .not_themeable(
                        "frame pixels",
                        "the set's own spinner icon, bundled with native-theme and turned a step further in each frame, recoloured by the showcase with foreground, opaque: the connector writes the colour over the SVG's currentColor or black with native-theme's colouriser (native-theme/icons.rs, colorize_monochrome_svg)",
                    )
            } else {
                info.not_themeable(
                    "frame pixels",
                    "the icon theme's own indicator artwork, its currentColor drawn in foreground only where the artwork sets no colour of its own, so a colour its stylesheet sets (Breeze's .ColorScheme-Text) and a multi-colour sprite stay as drawn (native-theme/icons.rs, fill_current_color)",
                )
            };
            info.instance("frames", format!("{count}, {duration_ms}ms each"))
                .instance(
                    "animation",
                    if reduce_motion {
                        "none: reduced motion is on, so the showcase shows the first frame and its timer steps no further (showcase-gpui/app.rs, start_animation_timer)".to_string()
                    } else {
                        format!("the showcase steps through the frames on a timer of its own, one every {duration_ms}ms; under reduced motion it holds the first (showcase-gpui/app.rs, start_animation_timer)")
                    },
                )
        }
        AnimatedKind::Spin { duration_ms } => info
            .variant(format!("{set}, spin"))
            // An SVG element paints every shape in its text colour
            // (gpui/elements/svg.rs, Svg::paint), which the showcase
            // sets to foreground.
            .color(claim("icon", "foreground", t.foreground, "showcase"))
            .not_themeable(
                "icon pixels",
                "the icon theme's one indicator icon, drawn as a mask in the showcase's foreground: gpui turns an SVG element but not an image, so every shape takes that one colour (native-theme-gpui/icons.rs, with_spin_animation)",
            )
            .instance(
                "animation",
                if reduce_motion {
                    "none: reduced motion is on, so the icon stands still at its start angle and no frames are drawn for it (native-theme-gpui/icons.rs, with_spin_animation; gpui/elements/animation.rs, AnimationExt)".to_string()
                } else {
                    format!("a full turn every {duration_ms}ms (native-theme-gpui/icons.rs, with_spin_animation); under reduced motion it stands still at its start angle")
                },
            ),
    };
    let info = name_label(info, t)
        .color(claim("card border", "border", t.border, "showcase"))
        .not_themeable(
            "frame duration",
            "set by native-theme's loader, not by the icon set and not by the theme: a bundled set's one spinner icon is pre-rotated into frames of a fixed length, and a freedesktop theme's sprite sheet or single icon is given one. The model carries no animation timing",
        )
        .not_themeable(
            "geometry",
            "none: each card takes the showcase's own frame, which reads Theme::border, Theme::radius and the platform's layout.border_width (showcase-gpui/support.rs, demo_frame)",
        )
        .not_themeable(
            "card spacing",
            format!(
                "{} round the card's content, ANIMATED_CARD_PADDING, and {} between its icon and its label, ANIMATED_CARD_GAP: the showcase's own choices rather than a platform's, as the theme states no such card (unstated-sizes spec §3.1)",
                super::rems_text(crate::demo::ANIMATED_CARD_PADDING, t),
                super::rems_text(crate::demo::ANIMATED_CARD_GAP, t)
            ),
        );
    info.instance(
        "size",
        format!(
            "{}px, the showcase's own",
            px_text(ANIMATED_ICON_SIZE.as_f32())
        ),
    )
}

/// What `context` is, from platform-facts §2.1.8: what each platform calls
/// it and the size it documents, and what it documents none for.
fn icon_size_context(context: IconSizeContext) -> &'static str {
    match context {
        IconSizeContext::Toolbar => {
            "a toolbar's icons: 32pt regular and 24pt small on macOS, Fluent's AppBarButton 20 on Windows, KDE's MainToolbar group 22, GNOME's GTK_ICON_SIZE_NORMAL 16 (platform-facts §2.1.8)"
        }
        IconSizeContext::Small => {
            "small icons: macOS's sidebar icons, 16-20pt; SM_CXSMICON 16 on Windows; KDE's Small group 16; GNOME's GTK_ICON_SIZE_NORMAL 16 (platform-facts §2.1.8). The status bar's side-panel toggle and the items of the Layout page's Sidebar samples take this size"
        }
        IconSizeContext::Large => {
            "large icons: SM_CXICON 32 on Windows; KDE's Desktop group, 48 by Breeze's default; GNOME's GTK_ICON_SIZE_LARGE 32. macOS documents none (platform-facts §2.1.8)"
        }
        IconSizeContext::Dialog => {
            "a dialog's icon: KDE's Dialog group 32. macOS, Windows and GNOME document none; GNOME's 48 is GTK3's legacy (platform-facts §2.1.8)"
        }
        IconSizeContext::Panel => {
            "KDE's Panel group, 48 by Breeze's default, the C++ fallback. macOS, Windows and GNOME document none (platform-facts §2.1.8)"
        }
    }
}

/// A platform platform-facts §2.1.8 has a column for, as the native preset
/// installed names it.
#[derive(Clone, Copy)]
enum FactsPlatform {
    MacOs,
    Windows,
    Kde,
    Gnome,
}

impl FactsPlatform {
    /// The platform of the native preset `preset`; `None` for any other
    /// theme.
    fn of_preset(preset: &str) -> Option<Self> {
        match preset {
            "macos-monterey" => Some(Self::MacOs),
            "macos-tahoe" => Some(Self::MacOs),
            "windows-11" => Some(Self::Windows),
            "kde-breeze" => Some(Self::Kde),
            "adwaita" => Some(Self::Gnome),
            _ => None,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::MacOs => "macOS",
            Self::Windows => "Windows",
            Self::Kde => "KDE",
            Self::Gnome => "GNOME",
        }
    }

    /// Whether platform-facts §2.1.8 documents a size for `context` on this
    /// platform: its (none) cells are macOS's large, dialog and panel,
    /// Windows's dialog and panel, and GNOME's dialog and panel
    /// (platform-facts.md:1136-1140).
    fn documents(self, context: IconSizeContext) -> bool {
        !matches!(
            (self, context),
            (Self::MacOs, IconSizeContext::Large)
                | (
                    Self::MacOs | Self::Windows | Self::Gnome,
                    IconSizeContext::Dialog | IconSizeContext::Panel
                )
        )
    }
}

/// A cell of the Icon Sizes section: the chrome's icon `drawn`, of `set`,
/// at the size `context` names, `size` px where the installed 0.8.0 theme
/// states one at the context's home, under the theme installed as `preset`.
/// Its geometry line is recorded where `demo::icon_size_cell` applies the
/// builder.
pub fn icon_size(
    t: &Theme,
    context: IconSizeContext,
    drawn: &ChromeIcon,
    set: &str,
    size: Option<f32>,
    preset: &str,
) -> WidgetInfo {
    let field = context.home();
    let name = context.name();
    // A number for a context the installed native preset's platform
    // documents none for is the preset's, and its size line says so.
    let unsourced = match FactsPlatform::of_preset(preset) {
        Some(platform) if !platform.documents(context) => format!(
            ". platform-facts §2.1.8 documents no {name} size for {}, so this number has no platform source: native-theme's {preset} preset states it",
            platform.name()
        ),
        _ => String::new(),
    };
    let info = name_label(WidgetInfo::new("Icon").variant(format!("{name} size")), t);
    let info = match drawn {
        ChromeIcon::Builtin(_) | ChromeIcon::Loaded(..) => info
            // An Icon takes the text colour it inherits (icon.rs:253,
            // :303), which the showcase sets on its window.
            .color(claim(
                "icon, inherited foreground",
                "foreground",
                t.foreground,
                "showcase",
            ))
            .instance(
                "size",
                match size {
                    Some(size) => format!("{}px, {field}{unsourced}", px_text(size)),
                    None => format!("upstream's own, the inherited text size: no native theme is installed, or it states no {field}, so no builder applies (icon.rs, Icon::into_svg)"),
                },
            ),
        // An image keeps its own colours (`chrome_icon_note`), and is drawn
        // at the side an Icon of the same Size takes (`demo::Glyph`).
        ChromeIcon::Raster(..) => info.instance(
            "size",
            match size {
                Some(size) => format!("{}px, {field}{unsourced}", px_text(size)),
                None => format!("the inherited text size, as an Icon given no size is drawn (icon.rs, Icon::into_svg): no native theme is installed, or it states no {field}, so no builder applies"),
            },
        ),
        ChromeIcon::Missing(_) | ChromeIcon::Unlisted(_) => info.instance(
            "size",
            match size {
                Some(size) => format!(
                    "{}px, {field}, which no icon shows{unsourced}",
                    px_text(size)
                ),
                None => format!("none: no native theme is installed, or it states no {field}, and no icon shows"),
            },
        ),
    };
    info.not_themeable("cell spacing", cell_spacing(t))
        .instance("field", field)
        .instance("context", icon_size_context(context))
        .instance(
            "unstated",
            "where the context line says a platform documents none, the size above has no platform source: native-theme's preset states that number, not the platform (platform-facts §2.1.8)",
        )
        .instance(
            "icon",
            chrome_icon_note(drawn, set, "the cell shows the context's name alone"),
        )
}
