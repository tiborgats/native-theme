//! iced toolkit connector for native-theme.
//!
//! Gives an iced application the colours, fonts and widget geometry of the
//! platform it runs on (KDE Plasma, GNOME, macOS, Windows), read from the OS
//! at run time, or of one of native-theme's bundled presets. [`from_system()`]
//! and [`from_preset()`] return an iced `Theme` and the [`ResolvedTheme`] it
//! was built from: the `Theme` colours iced's built-in widget styles, and the
//! `styles` functions and the metric helpers read everything else off the
//! `ResolvedTheme`.
//!
//! # Quick Start
//!
//! A whole application: load a theme, give iced its `iced::Theme` and the
//! window's background (`styles::application`, feature `widgets`), and
//! style each widget from the `ResolvedTheme` kept
//! beside it:
//!
//! ```rust,no_run
//! # #[cfg(feature = "widgets")]
//! # mod app {
//! use iced::Element;
//! use iced::widget::{button, column, text};
//! use native_theme_iced::{AccessibilityPreferences, ResolvedTheme, font_size, from_preset, styles};
//!
//! struct App {
//!     theme: iced::Theme,
//!     resolved: ResolvedTheme,
//! }
//!
//! #[derive(Debug, Clone)]
//! enum Message {
//!     Save,
//! }
//!
//! fn update(_app: &mut App, _message: Message) {}
//!
//! fn view(app: &App) -> Element<'_, Message> {
//!     let r = &app.resolved;
//!     // iced draws a text given no size at its own default, whatever the theme.
//!     let size = font_size(r, &AccessibilityPreferences::default());
//!     column![
//!         text("Hello").size(size),
//!         button(text("Save").size(size))
//!             .on_press(Message::Save)
//!             .style(styles::button_primary(r)),
//!     ]
//!     .into()
//! }
//!
//! fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let (theme, resolved) = from_preset("adwaita", false)?; // false: the light variant
//!     iced::application(
//!         move || App { theme: theme.clone(), resolved: resolved.clone() },
//!         update,
//!         view,
//!     )
//!     .theme(|app: &App| app.theme.clone())
//!     .style(|app: &App, theme| styles::application(&app.resolved)(theme))
//!     .run()?;
//!     Ok(())
//! }
//! # }
//! ```
//!
//! To follow the OS instead, load with [`from_system()`] (OS readers: the
//! `native` feature), which returns both halves in the OS's light or dark
//! mode, as a [`Loaded`], with the user's accessibility preferences beside
//! them:
//!
//! ```rust,no_run
//! use native_theme_iced::from_system;
//!
//! let loaded = from_system()?;
//! let (theme, resolved) = (loaded.theme, loaded.resolved);
//! # Ok::<(), native_theme_iced::Error>(())
//! ```
//!
//! # Manual Path
//!
//! For full control over the resolve/validate/convert pipeline:
//!
//! ```rust
//! use native_theme_iced::{ColorMode, Theme, to_theme_in};
//!
//! let nt = Theme::preset("catppuccin-mocha")?;
//! // `resolved.mode` is the mode of the variant resolved: the other one where
//! // the preset has only that.
//! let resolved = nt.resolve(ColorMode::Light)?;
//! let theme = to_theme_in(&resolved.variant, "My App", resolved.mode);
//! # Ok::<(), native_theme_iced::Error>(())
//! ```
//!
//! # Kerning
//!
//! Qt, GTK (Pango), WinUI and AppKit shape every text with the font's
//! kerning. iced 0.14 does not by default: its default, `Shaping::Auto`,
//! shapes text that is all ASCII with `Shaping::Basic` (`iced_graphics`
//! 0.14.0 `src/text.rs:325-337`), which sets each glyph at its own advance,
//! with no kerning and no font fallback (cosmic-text 0.15.0 `shape_skip`,
//! `src/shape.rs:475-515`), so pairs like "AV", "To" and "Wa" stand further
//! apart than the platform sets them.
//!
//! The `advanced-shaping` feature, on by default, turns on `iced_core`'s
//! feature of that name, which makes `Shaping::Advanced` the default
//! (`iced_core` 0.14.0 `src/text.rs:167-177`). Cargo builds one `iced_core`
//! for the application and this crate, so depending on this crate is enough:
//! every text that sets no shaping of its own is kerned -- `text`, and the
//! labels of checkboxes, radios, togglers, pick lists and combo boxes. (Text
//! inputs and text editors shape with `Shaping::Advanced` already.) Two
//! things keep a text unkerned: `.shaping(Shaping::Basic)` or
//! `.shaping(Shaping::Auto)` set on it, and `default-features = false`
//! without `advanced-shaping`. iced's own docs call advanced shaping the
//! costlier of the two; it is what the platforms do for every text.
//!
//! # Two layers of colour
//!
//! [`to_theme()`] builds an iced `Theme` whose `Palette` and `Extended`
//! palette carry the platform's colours, so iced's built-in widget styles pick
//! them up with no further code. That palette has six colours, though, and a
//! widget state it has no slot for -- a button's pressed fill, an input's
//! focus border, a switch's track -- is a value iced derives by lightening or
//! darkening. The palette cannot correct that: the slot does not exist.
//!
//! The `styles` module does (feature `widgets`, on by default). It has one
//! function per widget, each returning
//! a closure for that widget's style setter, and every colour, border and
//! radius it emits is a field of the resolved theme. A `Style` field the
//! native model does not carry is read from iced's own default at run time,
//! never written as a literal, except where the platform draws nothing: a
//! transparent fill, a zero width or radius, `Border::default()` or
//! `Shadow::default()`.
//!
//! ```rust
//! # #[cfg(feature = "widgets")] {
//! use iced::widget::{Button, button};
//! use native_theme_iced::{from_preset, styles};
//!
//! let (_theme, resolved) = from_preset("kde-breeze", false)?;
//! let save: Button<'_, ()> = button("Save").style(styles::button_primary(&resolved));
//! # }
//! # Ok::<(), native_theme_iced::Error>(())
//! ```
//!
//! Both layers are held to a mapping contract by this crate's tests: every
//! palette slot and every `Style` field the connector writes is asserted equal
//! to the native field it claims, over all bundled presets in both modes, and
//! every foreground the style functions place on a fill is asserted to be no
//! less readable than the platform's own pair.
//!
//! # Features
//!
//! | Feature | Default | Enables |
//! |---------|---------|---------|
//! | `widgets` | yes | `styles`, `button_padding`, `input_padding`, `text_area_padding`, `combo_box_padding`, `button_content_min_size`, `at_least`, `switch`, `switch_over`, `radio`, `pick_list_handle`, `tab_indicator`, `tab_indicator_line`, `tab_flares` and `focus_ring`, through `iced_widget` |
//! | `spinner` | yes | [`Spinner`], the icon set's animated loading indicator (or an arc at `spinner.*`), through `iced_widget`'s `svg`, `image` and `canvas`; implies `widgets` |
//! | `iced_aw` | no | `styles::aw`, for the `iced_aw` widgets iced itself lacks (card, menu bar, tab bar, sidebar, selection list, spinner); implies `widgets` |
//! | `material-icons`, `lucide-icons`, `system-icons`, `svg-rasterize` | yes | the matching `native-theme` icon features |
//! | `system-fonts` | yes | `system_font_family`, the family iced's font database holds for a theme font, and `font`, the whole iced `Font` of one, through `native-theme/system-fonts` |
//! | `advanced-shaping` | yes | kerned text in the whole application: `iced_core`'s `advanced-shaping`, which makes `Shaping::Advanced` every text's default (see [Kerning](#kerning)) |
//! | `native` | no | the OS readers, `native-theme/native`; without one (or native-theme's `kde`, `portal`, `macos`, `windows`), [`from_system()`] is the platform preset on Linux and an error on macOS and Windows |
//! | `watch` | no | `theme_changes`, the OS theme's changes as an iced `Subscription`, through `native-theme/watch` and `iced_futures` (see [Runtime theme change](#runtime-theme-change)) |
//!
//! Every feature adds coverage. `default-features = false` leaves the palette
//! and the metric helpers that need `iced_core` only; `button_padding`,
//! `input_padding`, `text_area_padding`, `combo_box_padding` and
//! `button_content_min_size` read
//! iced's own default padding from `iced_widget`, and `at_least` lays out
//! `iced_widget`'s column, row and space, so `widgets` gates them as well.
//!
//! # Accessibility
//!
//! [`from_system()`] returns the user's [`AccessibilityPreferences`] in
//! [`Loaded::accessibility`]. The OS text-scaling factor applies to every text size:
//! [`scaled_text_size()`] scales any size the resolved theme states (a
//! widget's font, a `text_scale` role), and [`font_size()`] and
//! [`mono_font_size()`] are that for the default fonts; a factor that is not
//! finite and positive is ignored. With a preset there is no OS reading:
//! `AccessibilityPreferences::default()` scales by one, and
//! `native_theme_iced::native_theme::detect::accessibility_preferences()` (the
//! source crate, re-exported) gives the OS's under the preset, cached;
//! `AccessibilityPreferences::from_system()` runs the platform reader each
//! time. [`is_reduced_motion()`], [`is_high_contrast()`],
//! [`is_reduced_transparency()`] and [`text_scaling_factor()`] read the four
//! preferences of a [`SystemTheme`], as in the gpui and egui connectors.
//!
//! # What each flag does
//!
//! | Flag | The connector applies | The application forwards |
//! |------|-----------------------|--------------------------|
//! | `text_scaling_factor` | nothing on its own: a `Theme` is a palette, with no text size | each text size, through [`font_size()`], [`mono_font_size()`] or [`scaled_text_size()`] ([`AccessibilityPreferences::scaled`]) |
//! | `reduce_motion` | `Spinner::view` (feature `spinner`) holds the spinner still when passed `true` | the flag to `Spinner::view` and to its own animations |
//! | `reduce_transparency` | nothing: a palette has nothing for it to act on (`docs/archive/todo_closed.md`, the item "`to_theme` takes no `AccessibilityPreferences`") | the flag where it draws translucent surfaces |
//! | `high_contrast` | nothing, by design: high contrast belongs in the theme data, which a reader fills with what the platform draws under it (the Windows reader writes the high-contrast system colours, the GNOME reader libadwaita's high-contrast focus ring, and the macOS reader's system colours follow Increase Contrast, `docs/evidence/os-probe/2026-10-26-run-40320895749/os-probe-macos-14/increase-contrast-on/probe.toml`), so the theme carries it already; [`is_high_contrast`] reads the flag | its own colours, if they should change |
//!
//! # Runtime theme change
//!
//! With the `watch` feature and a reader feature (`native`), `theme_changes()`
//! is an iced `Subscription` of the OS theme's changes. Return it from the
//! application's `subscription()`; on each change call
//! `native_theme_iced::native_theme::detect::invalidate_caches()` (the source
//! crate, re-exported, so no second dependency names it), read the theme
//! again with the entry point the application used ([`from_system()`], or
//! `SystemTheme::from_system_with_preset(name)` and
//! [`SystemThemeExt::to_iced_theme`] for a pinned preset), and rebuild what
//! was built from the old theme, such as the `Spinner`:
//!
//! ```rust,no_run
//! # #[cfg(all(feature = "watch", feature = "spinner"))]
//! # mod example {
//! use native_theme_iced::native_theme::detect::invalidate_caches;
//! use native_theme_iced::{Loaded, Spinner, from_system, theme_changes};
//!
//! struct State {
//!     loaded: Loaded,
//!     spinner: Spinner,
//! }
//!
//! #[derive(Debug, Clone)]
//! enum Message {
//!     ThemeChanged,
//! }
//!
//! fn subscription(_state: &State) -> iced::Subscription<Message> {
//!     // A watcher that cannot start (a desktop with none) yields its error
//!     // once; this drops it.
//!     theme_changes().filter_map(|changed| changed.ok().map(|_| Message::ThemeChanged))
//! }
//!
//! fn update(state: &mut State, message: Message) {
//!     match message {
//!         Message::ThemeChanged => {
//!             invalidate_caches();
//!             if let Ok(loaded) = from_system() {
//!                 state.spinner =
//!                     Spinner::new(&loaded.resolved, loaded.icon_set, loaded.icon_theme.as_deref());
//!                 state.loaded = loaded;
//!             }
//!         }
//!     }
//! }
//! # }
//! ```
//!
//! The watcher runs while `subscription()` returns `theme_changes()`. KDE
//! Plasma, GNOME and Budgie, macOS and Windows are watched; on another Linux
//! desktop, or without a reader feature, the subscription yields
//! [`Error::WatchUnavailable`] once and ends (`theme_changes`' own doc lists
//! the other errors).
//!
//! # Font Configuration
//!
//! A font in the resolved theme is a family, a size, a CSS weight and a
//! style. With `system-fonts`, `font` makes the iced `Font` of one: the
//! family iced's font database holds for it (`system_font_family`), its
//! weight ([`to_iced_weight`]) and its style. iced's `Family::Name` takes a
//! `&'static str` (`iced_core` 0.14 `font.rs:46`) while a family name is an
//! `Arc<str>`, so `font` leaks each distinct family once and reuses it.
//! Without the feature, do the same with the stated family;
//! `intern_font_family` gives one `Arc<str>` per name to key that by:
//!
//! ```rust,no_run
//! let (_, resolved) = native_theme_iced::from_preset("catppuccin-mocha", true)?;
//! let spec = &resolved.defaults.font;
//! #[cfg(feature = "system-fonts")]
//! let font = native_theme_iced::font(spec);
//! #[cfg(not(feature = "system-fonts"))]
//! let font = {
//!     use native_theme_iced::native_theme::theme::intern_font_family;
//!     use std::collections::HashMap;
//!     use std::sync::Arc;
//!
//!     let mut families: HashMap<Arc<str>, &'static str> = HashMap::new();
//!     let family: &'static str = *families
//!         .entry(intern_font_family(&spec.family))
//!         .or_insert_with_key(|name| Box::leak(name.to_string().into_boxed_str()));
//!     iced::Font {
//!         family: iced::font::Family::Name(family),
//!         weight: native_theme_iced::to_iced_weight(spec.weight),
//!         ..iced::Font::DEFAULT
//!     }
//! };
//! # let _ = font;
//! # Ok::<(), native_theme_iced::Error>(())
//! ```
//!
//! iced 0.14 draws text with cosmic-text 0.15, which takes a face only where
//! the family has one at exactly the weight asked for
//! (`font/fallback/mod.rs:279-287`, `:446-456`), and fontdb 0.23 files each
//! face at the one weight its OS/2 table states, a variable font too
//! (`lib.rs:1034-1037`). A weight the family has no face of, like a family
//! the font database does not hold, falls through to the platform's
//! fallback families, whatever they are: cosmic-text's macOS list has
//! `.SF NS` first and the monospace Menlo second
//! (`font/fallback/macos.rs:30-38`), so bold text asked of the system font
//! can be drawn in Menlo Bold.
//!
//! To draw a stated weight of a variable family, file a face for it: where
//! the family has no face at the weight but a face's `wght` axis covers it,
//! push a copy of that face's `fontdb::FaceInfo` at the weight into the
//! database iced draws from (`iced::advanced::graphics::text::font_system()`,
//! `raw().db_mut()`, behind iced's `advanced` feature). cosmic-text sets the
//! `wght` axis of the face it matched to the weight asked for, both when it
//! shapes the text (`font/mod.rs:139-142`) and when it rasterises the
//! glyphs (`swash.rs:20-40`), so the platform's own font is drawn at the
//! true weight. Where no face covers the weight, ask for the family's nearest
//! weight instead. The showcase does both (`drawable_font` and
//! `register_weight` in `examples/showcase-iced.rs`). cosmic-text 0.19
//! matches a variable face at any weight its axis covers
//! (`variable_weight_match`, `font/system.rs:38-44`), which makes filing
//! faces unnecessary once iced draws with it.
//!
//! # Theme Field Coverage
//!
//! The connector maps a subset of [`ResolvedTheme`] to iced's theming system:
//!
//! | Target | Fields | Source |
//! |--------|--------|--------|
//! | `Palette` (6 fields) | background, text, primary, success, warning, danger | `defaults.*` |
//! | `Extended` overrides (9) | background.base.text, secondary.base + strong, background.weak.color/text, primary/success/danger/warning.base.text | `input.placeholder_color`, `defaults.surface_color`, `defaults.text_color`, `defaults.{accent,success,danger,warning}_text_color` |
//! | `styles` (35 functions) | every `Style` field of button (six classes), toggle button, toolbar button, a dialog's default button, text input, text editor, checkbox, radio, toggler, pick list, menu, slider, scrollable, progress bar, rule, pane grid split lines, tooltip, card container, segmented control, its segments and the separators between them, expander header and frame, the dialog's container (`dialog.background_color`, `.border`, `.body_font.color`), the toolbar's container and its bottom rule (`toolbar.background_color`, `.font.color`, `.border.color`), and the application's base style (`window.background_color`); scrollbar widths and embedding | the widget's own resolved theme (`menu`, a drop-down's: its fill the menu's, its line the popover's border's, as the platforms frame a popup); fields the model lacks come from iced's default |
//! | Widget metrics | button, input, text-area and combo-box padding (the stated sides inside the border, iced's own default for the others; `widgets` feature), any widget's padding over a default the caller names (`padding_or`, `padding_inside_border`) or where every side is stated (`stated_padding`), minimum control heights as a line height (`control_line_height`), a button's minimum size (`button_content_min_size`, `at_least`; `widgets` feature), border radius, scrollbar width, a tooltip's show delay (`tooltip_show_delay`, for `Tooltip::delay`), a table header's height (`list_header_height`), a dialog's padding inside its border and its bounds (`dialog_padding`, `dialog_max_width`, `dialog_max_height`, `dialog_min_width`, `dialog_min_height`), its button gap and order (`dialog_button_gap`, `dialog_button_order`), a toolbar's padding, item gap, outer height and rule width (`toolbar_padding`, `toolbar_item_gap`, `toolbar_bar_height`, `toolbar_border_line_width`) | Per-widget resolved fields |
//! | Typography | font family/size/weight, mono family/size/weight, line height, the text scale (`text_scale`) | `defaults.font.*`, `defaults.mono_font.*`, `text_scale.*` |
//! | Color helpers | `border_color`, `link_color`, `selection_background`, `list_header_hover_background`, `list_header_active_background`, `info_color`, `info_text_color`, `warning_text_color`, `focus_ring_color`; `expander_arrow_color`, `dialog_title_font_color` | `defaults.*`; the widget's own |
//! | Geometry helpers | disabled_opacity | `defaults.*` |
//! | Widgets (`widgets` feature; `Spinner`, `spinner`) | a switch at the stated track and thumb sizes (`switch`, `switch_over`), a radio at the stated indicator and dot sizes (`radio`), the focus ring round a field (`focus_ring`), the active tab's line (`tab_indicator`, `tab_indicator_line`) and outward corners (`tab_flares`), the drop-down chevron (`pick_list_handle`), the loading indicator (`Spinner`) | `switch.*`; `checkbox.*`; `defaults.focus_ring_*`; `tab.*`; `combo_box.arrow_icon_size`; `spinner.*` |
//!
//! A helper that returns one `ResolvedTheme` leaf, converted to iced's type or
//! scaled by the text-scaling factor, is named after the leaf's path, without
//! the leading `defaults.` and a unit suffix: `defaults.border.corner_radius`
//! is `border_corner_radius`, `scrollbar.groove_width` is
//! `scrollbar_groove_width`, the same name in the iced, gpui and egui
//! connectors (`scripts/check_connector_parity.py` checks it).
//!
//! Per-widget geometry that is not a `Style` field (e.g. an indicator's size,
//! a track's height, a label gap) is not mapped, because iced takes it through
//! inline widget configuration rather than through the theme. Read it from the
//! `ResolvedTheme` you pass to [`to_theme()`] and hand it to the widget's
//! builder -- `Checkbox::size`, `Toggler::size`, `ProgressBar::girth`, the
//! thickness argument of `rule::horizontal`, `TextEditor::min_height` for
//! `input.min_height`. Where a widget has such a receiver, its `styles`
//! function's doc comment names it. A widget's size setter takes the extent
//! itself, with no minimum form, so a platform minimum passed there would
//! make the widget exactly that size; the minimum heights of the single-line
//! controls reach iced as a line height instead ([`control_line_height()`],
//! for `input.min_height` and `combo_box.min_height`), and a button's
//! minimum size as a floor under its label ([`at_least()`] of
//! [`button_content_min_size()`]).
//!
//! # What iced cannot take
//!
//! iced takes a theme through three receivers: its palette, each widget's
//! `Style`, and each widget's builder. Some of what a theme states has a
//! place in none of them:
//!
//! - **Widgets iced lacks.** The theme values of the widgets neither iced
//!   0.14 nor `iced_aw` 0.14.1 has, the popover's and the status bar's,
//!   reach nothing, but for four `popover.border` leaves, which iced's menus
//!   take, as the platforms frame a popup: a drop-down (`styles::menu`) is
//!   lined in `popover.border`'s colour and width, and an `iced_aw` menu
//!   (`styles::aw::menu`) is framed in its colour, width and corner radius,
//!   with `iced_aw`'s shadow only where `popover.border.shadow_enabled`
//!   states one; so a theme's `menu.border` colour and width reach neither.
//!   The drop-down's panel and an `iced_aw` menu's panels fill from
//!   `menu.background_color`; an `iced_aw` `MenuBar` itself lies on
//!   `toolbar.background_color`, the tools area's fill, unframed. A dialog,
//!   which neither iced nor `iced_aw` has either, is the consumer's
//!   `container`, which `styles::dialog` and the `dialog_*` helpers style;
//!   `dialog.entrance` and `.icon_size` reach nothing: no iced widget
//!   animates a dialog's entrance, and iced has no dialog widget to draw a
//!   type icon. An `iced_aw` `Card` is not the dialog's receiver: its head,
//!   body and foot take styles of their own, and only its maxima match a
//!   dialog's. A toolbar, which neither has either, is the consumer's
//!   `container` with a rule under it, which `styles::toolbar`,
//!   `styles::toolbar_rule` and the `toolbar_*` helpers style; its items'
//!   text takes `toolbar.font`, through [`font`] (`system-fonts`) at
//!   [`scaled_text_size`] of `toolbar.font.size`.
//! - **Menu items.** `iced_aw` paints a menu's highlight, `path`, and its
//!   outline, `path_border` (`menu.hover_border_color`), only under
//!   `DrawPath::Backdrop`; under its default, `FakeHovering`, the highlight
//!   is the item's own widget, and under `Backdrop` it also outlines an open
//!   bar title, which Breeze does not. A menu's items and a menu bar's
//!   titles are the application's own widgets: the hovered item's outline,
//!   a pressed item (`menu.active_background`, `.active_text_color`;
//!   `iced_aw`'s path has no pressed status), the titles' fills
//!   (`menu.bar_hover_background`, `.bar_open_background`,
//!   `.bar_hover_text_color`) and their padding (`menu.bar_padding_*`), and
//!   the rows' geometry (`menu.min_row_height`, and the panel's padding,
//!   `menu.panel_padding_*`, given to `Menu::padding`) are drawn where the
//!   application builds them. No iced menu draws an icon, so
//!   `menu.icon_text_gap` reaches nothing, and the padding is per physical
//!   side: iced 0.14 has no layout direction. iced's drop-down outlines no
//!   highlighted row: its menu `Style` has no border for one (`iced_widget`
//!   0.14.2 `src/overlay/menu.rs:598-611`).
//! - **Lists and tables.** A `SelectionList` fills a hovered row with a quad
//!   whose border is hardcoded 0 wide, so `list.hover_border_color` has no
//!   receiver there; a list built of the application's own rows outlines a
//!   hovered row itself. A `SelectionList` has no column header either, so
//!   `list.header_separator_color` has none.
//! - **A button's and a slider's focus.** An iced button takes no keyboard
//!   focus, so `button.focus_border_color` has no receiver (`styles::button`),
//!   and iced's slider has no focused status, so
//!   `slider.thumb_focus_border_color` is not drawn (`styles::slider`).
//! - **The window frame.** iced takes no colour for it (`decorations:
//!   bool`, `iced_core` 0.14 `window/settings.rs:65-66`); it passes the
//!   theme's light or dark flag to the window, which [`to_theme_in()`] sets
//!   from the colour mode.
//! - **The default text size.** iced fixes it when the renderer is created,
//!   so a text given no size stays at iced's default under every theme (see
//!   [`font_size()`]).
//! - **Minimum widths.** A combo box's or a progress bar's minimum width has
//!   no receiver (see the paragraph above for the minimum heights).
//! - **A combo box's focus ring.** iced's `ComboBox` passes the focus
//!   operation to no field, so `focus_ring` (feature `widgets`) cannot ring
//!   it.
//! - **`iced_aw`'s card close button.** `Card::on_close` styles its button
//!   with the default card class, not the card's own, so `close_color`
//!   never reaches it (`styles::aw::card`, feature `iced_aw`).
//! - **High contrast and reduced transparency.** iced's theme has no
//!   receiver for either; high contrast reaches the application through the
//!   theme data instead (see *What each flag does*).
//! - **`spinner.min_diameter`.** The `Spinner` offers no size of its own for
//!   it to bound.
//! - **The caret's blink.** iced draws the caret 500 ms shown and 500 ms
//!   hidden, a private constant of its text input and text editor, and never
//!   stops (`iced_widget` 0.14.2 `src/text_input.rs:1693`,
//!   `src/text_editor.rs:544`): `input.caret_blink_on`, `.caret_blink_off` and
//!   `.caret_blink_timeout` reach nothing.
//!
//! Where iced's own widget has no field for what the platform draws, the
//! crate draws it with a widget of its own (feature `widgets`): `switch`
//! for a track that is not twice as wide as it is tall, `radio` for the
//! dot's size, `focus_ring` for a ring outside the field's edge,
//! `tab_indicator` and `tab_flares` for the active tab's line and WinUI 3's
//! folder-tab corners, and `pick_list_handle` for the platforms' open
//! chevron.

#![warn(missing_docs)]
#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]

#[cfg(test)]
mod compat;
#[cfg(all(test, feature = "iced_aw"))]
mod contract;
pub(crate) mod extended;
// The freedesktop icon-theme fixture the tests run in a child process.
#[cfg(all(test, target_os = "linux", feature = "system-icons"))]
use native_theme_test_fixtures as icon_fixture;
#[cfg(feature = "widgets")]
mod focus_ring;
pub mod icons;
pub mod next;
pub mod palette;
#[cfg(feature = "spinner")]
pub mod spinner;
#[cfg(feature = "widgets")]
pub mod styles;
#[cfg(feature = "widgets")]
mod tab_flares;
#[cfg(feature = "watch")]
mod watch;

#[cfg(feature = "spinner")]
pub use spinner::Spinner;
#[cfg(feature = "watch")]
pub use watch::theme_changes;

// The source crate, re-exported as the egui connector does, so an
// application reaches the rest of native-theme's API
// (`native_theme_iced::native_theme::detect::invalidate_caches()`) without a
// dependency of its own: a downstream `Cargo.toml` need not add a second
// one, whose version could drift from the connector's.
pub use native_theme;

// Re-export native-theme types that appear in public signatures.
pub use native_theme::color::Rgba;
pub use native_theme::error::Error;
pub use native_theme::icons::{
    AnimatedIcon, IconData, IconProvider, IconRole, IconSet, TransformAnimation,
};
#[cfg(feature = "watch")]
pub use native_theme::watch::ThemeChangeEvent;
pub use native_theme::{AccessibilityPreferences, Result};

#[cfg(target_os = "linux")]
pub use native_theme::detect::LinuxDesktop;

/// The README's code blocks, compiled as doctests so they cannot drift from the API; the
/// runtime-theme-change block needs feature `watch`, the `iced_aw` block `iced_aw`, the
/// spinner blocks `spinner` and the fonts block `system-fonts`.
#[cfg(all(
    doctest,
    feature = "watch",
    feature = "iced_aw",
    feature = "spinner",
    feature = "system-fonts"
))]
#[doc = include_str!("../README.md")]
pub struct ReadmeDoctests;

/// The iced theme of a palette and the extended palette's overrides: iced's
/// extended palette generated from `pal`, with `colors` written over it and
/// `Extended::is_dark` set from `scheme`.
pub(crate) fn theme_from(
    name: &str,
    pal: iced_core::theme::Palette,
    colors: extended::OverrideColors,
    scheme: native_theme::next::Scheme,
) -> iced_core::theme::Theme {
    iced_core::theme::Theme::custom_with_fn(name.to_string(), pal, move |p| {
        let mut ext = iced_core::theme::palette::Extended::generate(p);
        extended::apply_overrides(&mut ext, &colors);
        ext.is_dark = scheme == native_theme::next::Scheme::Dark;
        ext
    })
}

/// iced's own text-editor padding: `TextEditor::new` pads 5 on every side
/// (iced_widget 0.14.2 `src/text_editor.rs:152`, `Padding::new(5.0)`), a value
/// the crate keeps in the constructor rather than a constant.
#[cfg(feature = "widgets")]
const TEXT_EDITOR_PADDING: f32 = 5.0;

/// The room either side of an arrow `arrow` wide centred in a column
/// `column` wide; none where the arrow fills it.
#[cfg(feature = "widgets")]
fn arrow_column_margin(column: f32, arrow: f32) -> f32 {
    ((column - arrow) / 2.0).max(0.0)
}

/// [`next::control_line_height()`] of the theme's line height `multiplier`.
pub(crate) fn line_height_from(
    multiplier: f32,
    text_size: f32,
    min_height: f32,
    padding: iced_core::Padding,
) -> iced_core::text::LineHeight {
    let own = text_size * multiplier;
    let room = min_height - padding.top - padding.bottom;
    iced_core::text::LineHeight::Absolute(iced_core::Pixels(own.max(room)))
}

/// The sizes a [`next::switch_over()`] is laid out at: the track's width
/// and height, and the thumb's diameter on and off.
#[cfg(feature = "widgets")]
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SwitchLook {
    pub(crate) track_width: f32,
    pub(crate) track_height: f32,
    pub(crate) thumb_diameter: f32,
    pub(crate) unchecked_thumb_diameter: f32,
}

/// [`next::switch_over()`] at `look`'s sizes, coloured by `track`.
#[cfg(feature = "widgets")]
pub(crate) fn switch_from<'a, Message, Renderer>(
    look: SwitchLook,
    track: impl Fn(&iced_core::Theme, iced_widget::toggler::Status) -> iced_widget::toggler::Style + 'a,
    is_toggled: bool,
    on_toggle: Option<Message>,
) -> iced_core::Element<'a, Message, iced_core::Theme, Renderer>
where
    Message: Clone + 'a,
    Renderer: iced_core::Renderer + 'a,
{
    let round = iced_core::border::Radius::new(look.track_height / 2.0);
    let diameter = if is_toggled {
        look.thumb_diameter
    } else {
        look.unchecked_thumb_diameter
    };

    // A thumb taller than the track overhangs it above and below, and sits
    // flush with its ends (docs/platform-facts.md §2.21), so the switch is
    // as tall as the taller of the two, and the whole of it, the overhang
    // included, is hovered and pressed.
    iced_core::Element::new(SwitchBox {
        is_toggled,
        on_toggle,
        style: Box::new(track),
        width: look.track_width,
        track_height: look.track_height,
        round,
        diameter,
        last_status: None,
    })
}

/// The style a [`SwitchBox`] is coloured by: [`styles::toggler_over()`]'s.
#[cfg(feature = "widgets")]
type SwitchStyle<'a> = Box<
    dyn Fn(&iced_core::Theme, iced_widget::toggler::Status) -> iced_widget::toggler::Style + 'a,
>;

/// The switch [`switch_over()`] draws: one widget, as iced's `Toggler` is
/// (`toggler.rs:251-466`), the size of the track and of a thumb that
/// overhangs it, painting the track and then the thumb over it in
/// [`styles::toggler_over()`]'s colours for its status.
#[cfg(feature = "widgets")]
struct SwitchBox<'a, Message> {
    is_toggled: bool,
    on_toggle: Option<Message>,
    style: SwitchStyle<'a>,
    width: f32,
    track_height: f32,
    /// The track's corner radius where the style states none.
    round: iced_core::border::Radius,
    diameter: f32,
    /// The status of the last frame, which a change of asks for a redraw, as
    /// iced's `Toggler` keeps it (`toggler.rs:351-363`).
    last_status: Option<iced_widget::toggler::Status>,
}

#[cfg(feature = "widgets")]
impl<Message> SwitchBox<'_, Message> {
    fn height(&self) -> f32 {
        self.track_height.max(self.diameter)
    }

    /// The status under `cursor` in a switch at `bounds`.
    fn status(
        &self,
        bounds: iced_core::Rectangle,
        cursor: iced_core::mouse::Cursor,
    ) -> iced_widget::toggler::Status {
        use iced_widget::toggler::Status;
        let is_toggled = self.is_toggled;
        if self.on_toggle.is_none() {
            Status::Disabled { is_toggled }
        } else if cursor.is_over(bounds) {
            Status::Hovered { is_toggled }
        } else {
            Status::Active { is_toggled }
        }
    }
}

/// The track and the thumb of a switch at `bounds`: the track
/// `track_width` by `track_height`, the thumb `diameter` across, both centred
/// on its axis; the thumb inset by half the difference of the two heights from
/// the track's ends, at the right end while toggled, flush with them where it
/// overhangs the track.
#[cfg(feature = "widgets")]
fn switch_parts(
    bounds: iced_core::Rectangle,
    track_height: f32,
    diameter: f32,
    is_toggled: bool,
) -> (iced_core::Rectangle, iced_core::Rectangle) {
    let track = iced_core::Rectangle {
        x: bounds.x,
        y: bounds.center_y() - track_height / 2.0,
        width: bounds.width,
        height: track_height,
    };
    let end = ((track_height - diameter) / 2.0).max(0.0);
    let thumb = iced_core::Rectangle {
        x: if is_toggled {
            bounds.x + bounds.width - end - diameter
        } else {
            bounds.x + end
        },
        y: bounds.center_y() - diameter / 2.0,
        width: diameter,
        height: diameter,
    };
    (track, thumb)
}

#[cfg(feature = "widgets")]
impl<Message, Renderer> iced_core::Widget<Message, iced_core::Theme, Renderer>
    for SwitchBox<'_, Message>
where
    Message: Clone,
    Renderer: iced_core::Renderer,
{
    fn size(&self) -> iced_core::Size<iced_core::Length> {
        iced_core::Size::new(
            iced_core::Length::Fixed(self.width),
            iced_core::Length::Fixed(self.height()),
        )
    }

    fn layout(
        &mut self,
        _tree: &mut iced_core::widget::Tree,
        _renderer: &Renderer,
        limits: &iced_core::layout::Limits,
    ) -> iced_core::layout::Node {
        let size = iced_core::Size::new(self.width, self.height());
        iced_core::layout::Node::new(limits.resolve(
            iced_core::Length::Fixed(size.width),
            iced_core::Length::Fixed(size.height),
            size,
        ))
    }

    fn update(
        &mut self,
        _tree: &mut iced_core::widget::Tree,
        event: &iced_core::Event,
        layout: iced_core::Layout<'_>,
        cursor: iced_core::mouse::Cursor,
        _renderer: &Renderer,
        _clipboard: &mut dyn iced_core::Clipboard,
        shell: &mut iced_core::Shell<'_, Message>,
        _viewport: &iced_core::Rectangle,
    ) {
        use iced_core::{Event, mouse, touch, window};
        let bounds = layout.bounds();
        if let Some(on_toggle) = &self.on_toggle {
            // A press toggles it, as iced's `Toggler` (`toggler.rs:333-343`).
            if let Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerPressed { .. }) = event
                && cursor.is_over(bounds)
            {
                shell.publish(on_toggle.clone());
                shell.capture_event();
            }
        }
        let status = self.status(bounds, cursor);
        if let Event::Window(window::Event::RedrawRequested(_)) = event {
            self.last_status = Some(status);
        } else if self.last_status.is_some_and(|last| last != status) {
            shell.request_redraw();
        }
    }

    fn mouse_interaction(
        &self,
        _tree: &iced_core::widget::Tree,
        layout: iced_core::Layout<'_>,
        cursor: iced_core::mouse::Cursor,
        _viewport: &iced_core::Rectangle,
        _renderer: &Renderer,
    ) -> iced_core::mouse::Interaction {
        // As the button it replaces (`button.rs`, `mouse_interaction`).
        if self.on_toggle.is_some() && cursor.is_over(layout.bounds()) {
            iced_core::mouse::Interaction::Pointer
        } else {
            iced_core::mouse::Interaction::default()
        }
    }

    fn draw(
        &self,
        _tree: &iced_core::widget::Tree,
        renderer: &mut Renderer,
        theme: &iced_core::Theme,
        _style: &iced_core::renderer::Style,
        layout: iced_core::Layout<'_>,
        cursor: iced_core::mouse::Cursor,
        _viewport: &iced_core::Rectangle,
    ) {
        use iced_widget::toggler::Status;
        let bounds = layout.bounds();
        let is_toggled = self.is_toggled;
        let (track, thumb) = switch_parts(bounds, self.track_height, self.diameter, is_toggled);
        let t = (self.style)(theme, self.status(bounds, cursor));
        // The thumb takes the Active or the Disabled foreground, as iced's
        // toggler draws one thumb in every enabled status.
        let thumb_style = (self.style)(
            theme,
            if self.on_toggle.is_some() {
                Status::Active { is_toggled }
            } else {
                Status::Disabled { is_toggled }
            },
        );
        renderer.fill_quad(
            iced_core::renderer::Quad {
                bounds: track,
                border: iced_core::Border {
                    color: t.background_border_color,
                    width: t.background_border_width,
                    radius: t.border_radius.unwrap_or(self.round),
                },
                shadow: iced_widget::button::Style::default().shadow,
                snap: iced_widget::button::Style::default().snap,
            },
            t.background,
        );
        renderer.fill_quad(
            iced_core::renderer::Quad {
                bounds: thumb,
                border: iced_core::Border {
                    color: thumb_style.foreground_border_color,
                    width: thumb_style.foreground_border_width,
                    radius: iced_core::border::Radius::new(self.diameter / 2.0),
                },
                shadow: iced_widget::container::Style::default().shadow,
                snap: iced_widget::container::Style::default().snap,
            },
            thumb_style.foreground,
        );
    }
}

/// The sizes and the dot a [`next::radio()`] draws: the circle's width (iced's
/// own, `Radio::DEFAULT_SIZE`, where `None`), the gap to the label, and the
/// dot's diameter and colour where the theme states a dot size.
#[cfg(feature = "widgets")]
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct RadioLook {
    pub(crate) width: Option<f32>,
    pub(crate) label_gap: f32,
    pub(crate) dot: Option<(f32, iced_core::Color)>,
}

/// [`next::radio()`] at `look`, styled by `style`.
#[cfg(feature = "widgets")]
pub(crate) fn radio_from<'a, Message, Renderer>(
    look: RadioLook,
    style: impl Fn(&iced_core::Theme, iced_widget::radio::Status) -> iced_widget::radio::Style + 'a,
    radio: iced_widget::Radio<'a, Message, iced_core::Theme, Renderer>,
    is_selected: bool,
) -> iced_core::Element<'a, Message, iced_core::Theme, Renderer>
where
    Message: Clone + 'a,
    Renderer: iced_core::text::Renderer + 'a,
{
    use iced_widget::container;

    let (radio, width) = match look.width {
        Some(width) => (radio.size(width), width),
        None => (
            radio,
            iced_widget::Radio::<'a, Message, iced_core::Theme, Renderer>::DEFAULT_SIZE,
        ),
    };
    let radio = radio.spacing(look.label_gap);
    let Some((dot, colour)) = look.dot.filter(|(d, _)| d.is_finite() && *d >= 0.0) else {
        return radio.style(style).into();
    };
    let radio = radio.style(move |theme, status| iced_widget::radio::Style {
        dot_color: iced_core::Color::TRANSPARENT,
        ..style(theme, status)
    });
    // Laid out whether selected or not, so the radio keeps its place in the
    // widget tree, and its state, as the selection changes.
    let mark = container(iced_widget::Space::new())
        .width(dot)
        .height(dot)
        .style(move |_| container::Style {
            background: is_selected.then_some(iced_core::Background::Color(colour)),
            border: iced_core::border::rounded(dot / 2.0),
            ..container::Style::default()
        });
    let seat = container(mark)
        .width(width)
        .height(iced_core::Length::Fill)
        .align_x(iced_core::alignment::Horizontal::Center)
        .align_y(iced_core::alignment::Vertical::Center);
    iced_widget::Stack::new().push(radio).push(seat).into()
}

/// [`next::pick_list_handle()`] at `size`, or at the size iced gives
/// `Handle::Arrow` where `None`.
#[cfg(feature = "widgets")]
pub(crate) fn handle_at<Renderer>(
    size: Option<f32>,
) -> iced_widget::pick_list::Handle<Renderer::Font>
where
    Renderer: iced_core::text::Renderer,
{
    iced_widget::pick_list::Handle::Static(iced_widget::pick_list::Icon {
        font: Renderer::ICON_FONT,
        code_point: Renderer::SCROLL_DOWN_ICON,
        size: size.map(iced_core::Pixels),
        line_height: iced_core::text::LineHeight::default(),
        shaping: iced_core::text::Shaping::Basic,
    })
}

/// Lays `content` out at least `min` wide and tall, centred in the room the
/// minimum gives it, and at its own size where that is larger.
///
/// iced's widgets take their extent (`Button::width`, `Button::height`) with
/// no minimum form, so a platform minimum passed there would make the widget
/// exactly that size. This column holds a `min.width`-wide space above a row
/// of a `min.height`-tall space and the content: a column is as wide as its
/// widest child and a row as tall as its tallest, so the pair is the floor,
/// and the content grows past it. `button(at_least(label, min))`, `min` the
/// [`next::button_content_min_size`] of the theme as a `Size` (0 on an axis
/// it is `None`), is a button at least `button.body(NONE).min_size`.
///
/// Requires the `widgets` feature (on by default).
#[cfg(feature = "widgets")]
#[must_use]
pub fn at_least<'a, Message, Theme, Renderer>(
    content: impl Into<iced_core::Element<'a, Message, Theme, Renderer>>,
    min: iced_core::Size,
) -> iced_core::Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Theme: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    iced_widget::Column::new()
        .push(iced_widget::Space::new().width(min.width))
        .push(
            iced_widget::Row::new()
                .push(iced_widget::Space::new().height(min.height))
                .push(content)
                .align_y(iced_core::alignment::Vertical::Center),
        )
        .align_x(iced_core::alignment::Horizontal::Center)
        .into()
}

/// [`next::tab_indicator()`] of the line `look` draws, none where `None`.
#[cfg(feature = "widgets")]
pub(crate) fn tab_indicator_with<'a, Message, Renderer>(
    look: Option<IndicatorLook>,
    tab: impl Into<iced_core::Element<'a, Message, iced_core::Theme, Renderer>>,
    active: bool,
) -> iced_core::Element<'a, Message, iced_core::Theme, Renderer>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    let tab = tab.into();
    match look {
        Some(look) if active => iced_widget::Stack::new()
            .push(tab)
            .push(indicator_line(look))
            .into(),
        _ => tab,
    }
}

/// The line [`next::tab_indicator_line()`] draws: its colour, its thickness, the
/// edge it runs along and its corners, rounded on top as the tab's top
/// corners are where it runs along the top.
#[cfg(feature = "widgets")]
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct IndicatorLook {
    pub(crate) color: iced_core::Color,
    pub(crate) width: f32,
    pub(crate) align: iced_core::alignment::Vertical,
    pub(crate) radius: iced_core::border::Radius,
}

/// The corners of a line along the top that is rounded as the tab's top
/// corners are, `r`.
#[cfg(feature = "widgets")]
pub(crate) fn top_corners(r: f32) -> iced_core::border::Radius {
    iced_core::border::Radius {
        top_left: r,
        top_right: r,
        bottom_right: 0.0,
        bottom_left: 0.0,
    }
}

/// The line `look` draws, as wide as the space it is given.
#[cfg(feature = "widgets")]
pub(crate) fn indicator_line<'a, Message, Renderer>(
    look: IndicatorLook,
) -> iced_core::Element<'a, Message, iced_core::Theme, Renderer>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    let IndicatorLook {
        color,
        width,
        align,
        radius,
    } = look;
    let strip = iced_widget::container(iced_widget::Space::new())
        .width(iced_core::Length::Fill)
        .height(width)
        .style(move |_| iced_widget::container::Style {
            background: Some(color.into()),
            border: iced_core::Border {
                radius,
                ..iced_core::Border::default()
            },
            ..iced_widget::container::Style::default()
        });
    iced_widget::container(strip)
        .width(iced_core::Length::Fill)
        .height(iced_core::Length::Fill)
        .align_y(align)
        .into()
}

/// [`next::tab_flares()`] of the flares `look` draws, none where `None`.
#[cfg(feature = "widgets")]
pub(crate) fn tab_flares_with<'a, Message, Renderer>(
    look: Option<tab_flares::FlareLook>,
    tabs: impl Into<iced_core::Element<'a, Message, iced_core::Theme, Renderer>>,
    selected: &[usize],
) -> iced_core::Element<'a, Message, iced_core::Theme, Renderer>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    let tabs = tabs.into();
    match look {
        Some(look) => tab_flares::TabFlares::new(tabs, look, selected).into(),
        None => tabs,
    }
}

/// [`next::system_font_family`] of a font of `family`, `weight` and
/// `style`, with the platform's substitute for a missing family asked of
/// `substitute`.
#[cfg(feature = "system-fonts")]
pub(crate) fn family_drawn(
    family: &std::sync::Arc<str>,
    weight: u16,
    style: native_theme::theme::FontStyle,
    substitute: impl FnOnce(&str) -> Option<String>,
) -> std::sync::Arc<str> {
    let face = |name: &str| native_theme::fonts::system_face(name, weight, style);
    face(family)
        .or_else(|| substitute(family).and_then(|substitute| face(&substitute)))
        .map_or_else(|| family.clone(), |face| face.family)
}

/// [`next::font`] of a font of `family`, `weight` and `style`, at iced's
/// normal stretch.
#[cfg(feature = "system-fonts")]
pub(crate) fn font_of(
    family: &std::sync::Arc<str>,
    weight: u16,
    style: native_theme::theme::FontStyle,
) -> iced_core::Font {
    use iced_core::font::Style;
    use native_theme::theme::FontStyle;
    let drawn = family_drawn(
        family,
        weight,
        style,
        native_theme::fonts::substitute_family_cached,
    );
    iced_core::Font {
        family: iced_core::font::Family::Name(leaked_family(&drawn)),
        weight: to_iced_weight(weight),
        style: match style {
            FontStyle::Normal => Style::Normal,
            FontStyle::Italic => Style::Italic,
            FontStyle::Oblique => Style::Oblique,
        },
        ..iced_core::Font::DEFAULT
    }
}

/// `family` as a `&'static str`: leaked the first time the process asks for
/// it, and the same one every time after.
#[cfg(feature = "system-fonts")]
fn leaked_family(family: &str) -> &'static str {
    static LEAKED: std::sync::Mutex<std::collections::BTreeSet<&'static str>> =
        std::sync::Mutex::new(std::collections::BTreeSet::new());
    let mut leaked = LEAKED
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some(&name) = leaked.get(family) {
        return name;
    }
    let name: &'static str = Box::leak(family.to_owned().into_boxed_str());
    leaked.insert(name);
    name
}

/// Scales a text size by the user's text-scaling preference.
///
/// A factor that is not finite and positive is ignored, and a size whose
/// product with the factor is not a normal positive number is returned as
/// it is ([`AccessibilityPreferences::scaled`]).
/// `native_theme_egui::scaled_text_size` returns that product as it is, by
/// the egui connector's spec, §8.6, and the egui atlas writes egui's own
/// size in its place, with a `Note::ValueSanitised`.
#[must_use]
pub fn scaled_text_size(size: f32, prefs: &AccessibilityPreferences) -> f32 {
    prefs.scaled(size)
}

/// Convert a CSS font weight (100-900) to an iced [`Weight`](iced_core::font::Weight) enum.
///
/// Non-standard weights are rounded to the nearest standard value
/// (e.g., 350 -> Normal, 550 -> Semibold).
///
/// The weight goes into an `iced_core::Font` with the theme's family, which
/// the crate's *Font Configuration* section builds. iced 0.14 draws it only
/// where the family has a face at exactly that weight; elsewhere the text
/// falls through to another family, a monospace one on macOS, unless a face
/// is filed for the weight as that section describes.
///
/// # Example
///
/// ```rust
/// let (_, resolved) = native_theme_iced::from_preset("catppuccin-mocha", true)?;
/// let weight = native_theme_iced::to_iced_weight(
///     native_theme_iced::font_weight(&resolved),
/// );
/// # Ok::<(), native_theme_iced::Error>(())
/// ```
#[must_use]
pub fn to_iced_weight(css_weight: u16) -> iced_core::font::Weight {
    use iced_core::font::Weight;
    match css_weight {
        0..=149 => Weight::Thin,
        150..=249 => Weight::ExtraLight,
        250..=349 => Weight::Light,
        350..=449 => Weight::Normal,
        450..=549 => Weight::Medium,
        550..=649 => Weight::Semibold,
        650..=749 => Weight::Bold,
        750..=849 => Weight::ExtraBold,
        850.. => Weight::Black,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// With `advanced-shaping`, a text that sets no shaping of its own is
    /// shaped with the font's kerning: the default is `Shaping::Advanced`,
    /// not `Auto`, which shapes ASCII text without it. The dev-dependencies
    /// do not turn `iced_core`'s feature on, so this is the connector's.
    #[cfg(feature = "advanced-shaping")]
    #[test]
    fn text_is_kerned_by_default() {
        assert_eq!(
            iced_core::text::Shaping::default(),
            iced_core::text::Shaping::Advanced
        );
    }

    /// A family the system has no face of stays as stated where the
    /// platform substitutes none for it, or one the system has no face of
    /// either: iced then draws it in cosmic-text's own fallback.
    #[cfg(feature = "system-fonts")]
    #[test]
    fn system_font_family_keeps_a_family_no_system_has() {
        let family = std::sync::Arc::from("native-theme-no-such-family-7f3c1a");
        let drawn = |substitute: Option<&str>| {
            family_drawn(&family, 400, native_theme::theme::FontStyle::Normal, |_| {
                substitute.map(str::to_owned)
            })
        };
        assert_eq!(drawn(None).as_ref(), "native-theme-no-such-family-7f3c1a");
        assert_eq!(
            drawn(Some("native-theme-no-such-family-9e2b4d")).as_ref(),
            "native-theme-no-such-family-7f3c1a"
        );
    }

    /// `next::font` carries a text style's family, as
    /// `next::system_font_family` gives it, its weight and its slant, and
    /// leaks the family's name once: a second call for the family is given
    /// the same `&'static str`.
    #[cfg(feature = "system-fonts")]
    #[test]
    fn font_carries_the_spec_and_leaks_one_name_per_family() -> next::Mapped<()> {
        use iced_core::font::{Family, Style};
        use native_theme::next::{FontStyle, WidgetState};
        let name = |font: iced_core::Font| match font.family {
            Family::Name(name) => Some(name),
            _ => None,
        };
        let r = native_theme::next::Theme::preset(native_theme::next::Preset::Adwaita)
            .resolve(&native_theme::next::ThemeContext::light());
        let mut spec = r.button.label(WidgetState::NONE);
        spec.style = FontStyle::Italic;
        let built = next::font(&spec)?;
        assert!(name(built).is_some(), "a named family: {built:?}");
        assert_eq!(name(built), Some(next::system_font_family(&spec)?.as_ref()));
        assert_eq!(built.weight, to_iced_weight(spec.weight));
        assert_eq!(built.style, Style::Italic);
        assert_eq!(built.stretch, iced_core::Font::DEFAULT.stretch);
        assert!(
            name(built)
                .zip(name(next::font(&spec)?))
                .is_some_and(|(a, b)| std::ptr::eq(a, b)),
            "the family's name is leaked once"
        );
        let mut bolder = spec.clone();
        bolder.weight = 700;
        bolder.style = FontStyle::Normal;
        if next::system_font_family(&bolder)? == next::system_font_family(&spec)? {
            assert!(
                name(built)
                    .zip(name(next::font(&bolder)?))
                    .is_some_and(|(a, b)| std::ptr::eq(a, b)),
                "another face of the family takes the same name"
            );
        }
        Ok(())
    }

    /// A stated family the system lacks comes back as the family of the face
    /// `system_face` gives for the platform's substitute, as the gpui and
    /// egui connectors draw it: windows-11's "Segoe UI" on a Linux system
    /// without it is fontconfig's match for it.
    #[cfg(feature = "system-fonts")]
    #[test]
    fn system_font_family_takes_the_platform_substitute_for_a_family_the_system_lacks()
    -> next::Mapped<()> {
        let r = native_theme::next::Theme::preset(native_theme::next::Preset::Windows11)
            .resolve(&native_theme::next::ThemeContext::light());
        let spec = &r.typography.body;
        let slant = native_theme::theme::FontStyle::Normal;
        assert_eq!(spec.style, native_theme::next::FontStyle::Normal);
        if native_theme::fonts::system_face(&spec.family, spec.weight, slant).is_some() {
            eprintln!("this system has {:?}: nothing to substitute", spec.family);
            return Ok(());
        }
        let Some(face) =
            native_theme::fonts::substitute_family_cached(&spec.family).and_then(|substitute| {
                native_theme::fonts::system_face(&substitute, spec.weight, slant)
            })
        else {
            eprintln!(
                "the platform substitutes no family held for {:?}",
                spec.family
            );
            return Ok(());
        };
        let drawn = next::system_font_family(spec)?;
        assert_ne!(drawn, spec.family, "the stated family is not drawn");
        assert_eq!(drawn, face.family);
        Ok(())
    }

    fn scaled_prefs(text_scaling_factor: f32) -> AccessibilityPreferences {
        let mut prefs = AccessibilityPreferences::default();
        prefs.text_scaling_factor = text_scaling_factor;
        prefs
    }

    /// A size, a widget's label's and a text role's alike, is scaled by a
    /// finite, positive factor and left as it is by another.
    #[test]
    fn scaled_text_size_scales_every_size_alike() {
        let r = native_theme::next::Theme::preset(native_theme::next::Preset::KdeBreeze)
            .resolve(&native_theme::next::ThemeContext::light());
        let caption = next::text_scale(&r).caption;
        let button = r.button.label(native_theme::next::WidgetState::NONE);
        for size in [button.size_px, caption.size_px] {
            assert_eq!(scaled_text_size(size, &scaled_prefs(1.5)), size * 1.5);
            for factor in [0.0, f32::NAN, -1.0, f32::INFINITY] {
                assert_eq!(
                    scaled_text_size(size, &scaled_prefs(factor)),
                    size,
                    "factor {factor} should leave the size unscaled"
                );
            }
        }
    }

    /// `at_least` is the floor and no ceiling: laid out headlessly (iced's
    /// null renderer, `()`), smaller content takes the minimum and larger
    /// content its own size.
    #[cfg(feature = "widgets")]
    #[test]
    fn at_least_is_a_floor_under_the_content() {
        use iced_core::widget::Tree;
        let size_of = |content: iced_core::Size, min: iced_core::Size| {
            let mut element: iced_core::Element<'_, (), iced_core::Theme, ()> = at_least(
                iced_widget::Space::new()
                    .width(content.width)
                    .height(content.height),
                min,
            );
            let mut tree = Tree::new(&element);
            let limits = iced_core::layout::Limits::new(
                iced_core::Size::ZERO,
                iced_core::Size::new(1000.0, 1000.0),
            );
            let node = element.as_widget_mut().layout(&mut tree, &(), &limits);
            (node.size().width, node.size().height)
        };
        let min = iced_core::Size::new(66.0, 18.0);
        assert_eq!(size_of(iced_core::Size::new(41.0, 10.0), min), (66.0, 18.0));
        assert_eq!(size_of(iced_core::Size::new(90.0, 25.0), min), (90.0, 25.0));
        assert_eq!(size_of(iced_core::Size::new(90.0, 10.0), min), (90.0, 18.0));
    }

    #[test]
    fn to_iced_weight_standard_weights() {
        use iced_core::font::Weight;
        assert_eq!(to_iced_weight(100), Weight::Thin);
        assert_eq!(to_iced_weight(200), Weight::ExtraLight);
        assert_eq!(to_iced_weight(300), Weight::Light);
        assert_eq!(to_iced_weight(400), Weight::Normal);
        assert_eq!(to_iced_weight(500), Weight::Medium);
        assert_eq!(to_iced_weight(600), Weight::Semibold);
        assert_eq!(to_iced_weight(700), Weight::Bold);
        assert_eq!(to_iced_weight(800), Weight::ExtraBold);
        assert_eq!(to_iced_weight(900), Weight::Black);
    }

    #[test]
    fn to_iced_weight_non_standard_rounds_correctly() {
        use iced_core::font::Weight;
        assert_eq!(to_iced_weight(350), Weight::Normal);
        assert_eq!(to_iced_weight(450), Weight::Medium);
        assert_eq!(to_iced_weight(550), Weight::Semibold);
        assert_eq!(to_iced_weight(0), Weight::Thin);
        assert_eq!(to_iced_weight(1000), Weight::Black);
    }
}
