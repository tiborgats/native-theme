# gpui_platform_web 0.3.0, patched

A copy of the crates.io package of [`gpui_platform_web`](https://crates.io/crates/gpui_platform_web) 0.3.0
(`gpui_platform_web-0.3.0.crate`, SHA-256 `2d7d976cfb355527f06b3b5733649b0f0403dbf4187b8fb4c28bd2ce835cf5fa`, the
checksum crates.io's index lists), unpacked as shipped, licensed under Apache-2.0 (`LICENSE-APACHE`). The workspace's
root `Cargo.toml` puts it in place of the registry crate with `[patch.crates-io]` and leaves it out of the workspace's
members.

## The one change

In `Cargo.toml`, `[dependencies.unicode-properties]` asks `"0.1.3"` instead of `"=0.1.3"`, the change of upstream's
[zed-industries/gpui PR #567](https://github.com/zed-industries/gpui/pull/567), which fixes
[issue #565](https://github.com/zed-industries/gpui/issues/565). The exact pin cannot be resolved together with egui
0.38's `epaint`, which asks `unicode-properties` `0.1.5`, so without the change the workspace, which holds the egui and
the gpui connectors, has no lock with GPUI Kit 1.0.0. The line carries a comment saying it was changed. Nothing else is
edited or formatted: `Cargo.toml.orig`, `Cargo.lock` and `.cargo_vcs_info.json` are as shipped.

Only the wasm target compiles the crate's code. The published gpui connector is packaged and uploaded without this
patch and without the egui members, by `scripts/publish_gpui_alone.sh`.

## When it goes

When a gpui-kit release depends on a `gpui_platform_web` release with the relaxed requirement, the gpui connector's
floor moves to that gpui-kit, and this folder, the `[patch.crates-io]` entry, the workspace's `exclude`, and
`scripts/publish_gpui_alone.sh` with the steps that call it go together.
