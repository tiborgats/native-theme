# native-theme-build

Build-time code generator for custom icon roles in
[native-theme](https://crates.io/crates/native-theme).

[What it does](#what-it-does) · [Quick start](#quick-start) · [Core concepts](#core-concepts) · [Directory layout & mappings](#directory-layout--mappings) · [Multi-file builder](#multi-file-builder) · [Compile-time checks](#compile-time-checks)

## What it does

Reads a TOML manifest of your app's custom icon roles in `build.rs` and
generates a Rust enum implementing `native_theme::icons::IconProvider`:

```text
icons/icons.toml + */mapping.toml + *.svg
                  │
                  ▼  build.rs (native-theme-build)
         $OUT_DIR/app_icon.rs
                  │  include!
                  ▼  runtime (native-theme only)
       enum AppIcon: IconProvider
```

Each generated variant maps to its platform-specific identifier (SF Symbols,
Segoe Fluent, freedesktop, Material, Lucide) and optionally embeds bundled SVGs
via `include_bytes!`. Your final binary links against `native-theme` only —
nothing from `native-theme-build` ships at runtime.

Use this crate when you need domain-specific icons (e.g. `PlayPause`,
`SkipForward`, `GitBranch`) beyond `native-theme`'s built-in `IconRole`.
**MSRV:** Rust 1.88.0.

## Quick start

Add `native-theme-build` under `[build-dependencies]` and `native-theme` (with
the icon set features you use) under `[dependencies]`:

```toml
[build-dependencies]
native-theme-build = "0.8"

[dependencies]
native-theme = { version = "0.8", features = ["material-icons"] }
```

> Enable the runtime feature matching each icon set you load: `material-icons`
> for `material`, `lucide-icons` for `lucide`, and `system-icons` for
> `sf-symbols`, `segoe-fluent`, and `freedesktop`. Loaders return `None` when
> their feature is disabled.

1. Describe your roles and themes in `icons/icons.toml`:

```toml
# icons/icons.toml
name = "app-icon"
roles = ["play-pause", "skip-forward", "volume-up"]
bundled-themes = ["material"]
system-themes = ["sf-symbols", "segoe-fluent", "freedesktop"]
```

Valid theme names are `material`, `lucide`, `sf-symbols`, `segoe-fluent`, and
`freedesktop`. Each listed theme needs a `<theme>/mapping.toml` beside the
master TOML (see [Directory layout & mappings](#directory-layout--mappings)).

2. Generate the enum in `build.rs`:

```rust,no_run
use native_theme_build::UnwrapOrExit;

fn main() {
    native_theme_build::generate_icons("icons/icons.toml")
        .unwrap_or_exit()
        .emit_cargo_directives()
        .expect("failed to write generated code");
}
```

3. Include the generated file (named `<name>.rs` in snake_case, or after
   `.enum_name()` when overridden) and load icons:

<!-- `ignore`: `OUT_DIR` exists only in a crate with a build script. -->
```rust,ignore
include!(concat!(env!("OUT_DIR"), "/app_icon.rs"));
```

```rust,no_run
use native_theme::icons::MaterialLoader;
# use std::borrow::Cow;
# use native_theme::icons::IconProvider;
# use native_theme::icons::IconSet;
# #[derive(Debug)]
# enum AppIcon { PlayPause }
# impl IconProvider for AppIcon {
#     fn icon_name(&self, _: IconSet) -> Option<&str> { None }
#     fn icon_svg(&self, _: IconSet) -> Option<Cow<'static, [u8]>> { None }
# }

let icon = MaterialLoader::new(&AppIcon::PlayPause).load();
```

If your app depends only on a connector crate, point the generator at the
connector's re-export instead:
`IconGenerator::new().crate_path("native_theme_iced::native_theme")` (or
`native_theme_gpui::native_theme`, `native_theme_egui::native_theme`), and name
the loaders through it (`native_theme_iced::native_theme::icons::MaterialLoader`).

## Core concepts

- **Role** — a kebab-case name in `roles = [...]` that becomes a PascalCase enum
  variant (`"play-pause"` → `PlayPause`).
- **Bundled theme** (`bundled-themes`) — embeds local SVG files into your binary
  with `include_bytes!`.
- **System theme** (`system-themes`) — maps roles to OS icon identifiers looked
  up at runtime (SF Symbols on macOS, Segoe Fluent on Windows, freedesktop on
  Linux).
- **Generated enum** — written into `$OUT_DIR`, implementing
  `native_theme::icons::IconProvider` for use with every per-set loader.

## Directory layout & mappings

```text
icons/
  icons.toml           # master manifest passed to generate_icons()
  material/
    mapping.toml       # role → SVG filename (without .svg)
    play_pause.svg
    skip_next.svg
    volume_up.svg
  sf-symbols/
    mapping.toml       # role → SF Symbol name
  segoe-fluent/
    mapping.toml       # role → Segoe Fluent codepoint/name or stock icon
  freedesktop/
    mapping.toml       # role → freedesktop icon name (supports DE overrides)
```

### Mapping format

Simple mapping:

```toml
play-pause = "play_pause"
skip-forward = "skip_next"
volume-up = "volume_up"
```

Desktop-environment-aware mapping, for freedesktop, where desktops name icons
differently (a bundled theme rejects it, as it embeds one SVG per role):

```toml
play-pause = { kde = "media-playback-start", default = "media-play" }
```

- Every DE-aware table requires a `default` key (used on unlisted Linux desktops
  and non-Linux platforms).
- Recognized desktop keys: `kde`, `gnome`, `xfce`, `cinnamon`, `mate`, `lxqt`,
  `budgie`, `hyprland`, `sway`, `river`, `niri`, `wayfire`, `cosmic`. Unknown
  keys emit a `cargo::warning`.
- `segoe-fluent` values accept a hex codepoint (`"0xE8BB"`), a known Segoe
  Fluent glyph name (`"ChromeClose"`), or a Windows stock icon (`"SIID_*"`,
  `"IDI_QUESTION"`). Other names return `None` from `SegoeFluentLoader`.

## Multi-file builder

Combine multiple manifests or customize the enum name:

```rust,no_run
use native_theme_build::UnwrapOrExit;

fn main() {
    native_theme_build::IconGenerator::new()
        .source("icons/media.toml")
        .source("icons/navigation.toml")
        .enum_name("AppIcon")
        .generate()
        .unwrap_or_exit()
        .emit_cargo_directives()
        .expect("failed to write generated code");
}
```

Paths resolve relative to `CARGO_MANIFEST_DIR`, and `emit_cargo_directives()`
emits `cargo::rerun-if-changed` for every TOML and SVG file.

## Compile-time checks

`native-theme-build` fails the build with `cargo::error` (via
`.unwrap_or_exit()`, naming the file involved where there is one) when:

- Any declared role is missing from a theme's `mapping.toml`, or a mapping
  references an undeclared role
- A bundled theme's SVG file is missing on disk
- A role is duplicated within a manifest or across multi-source manifests
- A DE-aware mapping lacks `default` or appears in a bundled theme
- A theme name is unknown, duplicated, or listed in both `bundled-themes` and
  `system-themes`
- A role, enum name, `.crate_path()`, or `.derive()` is not a valid Rust
  identifier/path, or two roles collide onto the same PascalCase variant
- An icon name is empty, contains control/invisible characters, path separators,
  or `..`

Non-fatal issues (unused SVG files, unknown desktop keys, empty role/theme
lists) are reported as `cargo::warning` lines by `.emit_cargo_directives()`.

## Links

- [API reference on docs.rs](https://docs.rs/native-theme-build)
- [`native-theme` crate](../native-theme/)
- [CHANGELOG](../CHANGELOG.md)

## License

Licensed under any of

- [Apache License, Version 2.0](https://www.apache.org/licenses/LICENSE-2.0)
- [MIT License](https://opensource.org/licenses/MIT)
- [0BSD License](https://opensource.org/license/0bsd)

at your option.
