#!/usr/bin/env bash
# Feature-combination build check for every workspace crate.
#
# For each workspace member with a library target (from `cargo metadata
# --no-deps`), checks the library with no default features, with each feature
# of its `[features]` table alone (`--no-default-features --features F`,
# `default` excepted), and with all features: the coverage of `cargo hack
# check --each-feature` without a new tool. A combination fails when it does
# not build or when it emits a warning: cargo caps lints for dependencies, so
# every `warning:` line comes from a workspace crate. Prints one line per
# combination and exits non-zero when any fails, naming every failure at the
# end.
#
# A feature that changes a crate's dependencies rather than adding to them is
# left out of that crate's all-features run (it is still checked alone):
# native-theme-gpui's `gpui-fast` moves the connector to another GPUI core.
#
# A crate with an engine feature (native-theme-gpui's `gpui-pre`, its default
# GPUI engine; without an engine GPUI Kit does not build) names an engine in
# every combination: "no default features" is `--no-default-features
# --features gpui-pre`, and "feature F alone" `--no-default-features
# --features gpui-pre,F`, but a backend switch alone (`gpui-fast`), which is
# the other engine. Its all-features run is "all features but gpui-fast",
# and "all features but gpui-pre" is added, the form an application on GPUI
# Fast builds. Two more for native-theme-gpui: its default features with
# `gpui-kit/gpui-fast,gpui-kit/component`, an application's own gpui-kit
# switching the engine; and the GPUI Fast-only form's tree, `cargo tree -p
# native-theme-gpui --no-default-features --features gpui-fast -e normal` on
# Linux, macOS (x86_64 and aarch64) and Windows together, which must hold
# none of the default engine's crates (GPUI_PRE_ENGINE_CRATES: the crates of
# official GPUI 0.3.0 the default tree holds and the GPUI Fast-only tree does
# not, by `cargo tree` on those targets; the helper crates such as gpui_util,
# gpui_sum_tree and gpui-pre-macros stay, GPUI Fast and gpui-kit depend on
# them). The claim is made for those three platforms. (`--target all` holds
# none of them either since GPUI Fast 0.1.23, whose iOS platform crate is its
# own, gpui-fast-ios; measured 2026-12-15.)
#
#   scripts/check_features.sh
#
# Requires jq. scripts/check_release.sh, ci.yml (and through it publish.yml's
# CI run) and dependency-canary.yml run it.
set -euo pipefail

if ! command -v jq &>/dev/null; then
    echo "check_features.sh: jq is required (it reads the crates' features from cargo metadata); install jq and rerun" >&2
    exit 2
fi

ROOT=$(git rev-parse --show-toplevel 2>/dev/null || pwd)
cd "$ROOT"

# CI sets CARGO_TERM_COLOR=always; the excerpts and the warning scan read
# cargo's lines from their first character.
export CARGO_TERM_COLOR=never
# Cargo ends a build with a `warning:` notice when a dependency has code a
# future Rust will reject. The notice is about a dependency, not a workspace
# crate, and the warning scan would fail on it; `never` turns it off.
export CARGO_FUTURE_INCOMPAT_REPORT_FREQUENCY=never

METADATA=$(cargo metadata --no-deps --format-version 1)
CRATES=$(printf "%s" "$METADATA" | jq -r '
    .packages[]
    | select(any(.targets[]; any(.kind[]; . == "lib" or . == "proc-macro")))
    | .name')

# The features of a crate its all-features run leaves out (see the header).
backend_switches() {
    case "$1" in
        native-theme-gpui) echo "gpui-fast" ;;
        *) echo "" ;;
    esac
}

# The feature that gives a crate its default engine, named in every
# combination but a backend switch's alone (see the header).
engine_feature() {
    case "$1" in
        native-theme-gpui) echo "gpui-pre" ;;
        *) echo "" ;;
    esac
}

# The default engine's crates (official GPUI 0.3.0), none of which the GPUI
# Fast-only form of native-theme-gpui may depend on (see the header), and the
# targets its tree is read on.
GPUI_PRE_ENGINE_CRATES=(gpui gpui-macros gpui_platform gpui_platform_apple gpui_platform_linux
    gpui_platform_macos gpui_platform_windows gpui_renderer_d3d11 gpui_renderer_wgpu gpui_scheduler)
GPUI_FAST_ONLY_TARGETS=(x86_64-unknown-linux-gnu x86_64-apple-darwin aarch64-apple-darwin
    x86_64-pc-windows-msvc)

FAILURES=()
TOTAL=0

check() {
    # $1 = crate, $2 = label, $3... = cargo check flags
    local crate="$1"
    local label="$2"
    shift 2
    local log
    local status=0
    local reason=""
    TOTAL=$((TOTAL + 1))
    log=$(cargo check -p "$crate" --lib "$@" 2>&1) || status=$?
    if [ "$status" -ne 0 ]; then
        reason="does not build"
    elif grep -q '^warning:' <<<"$log"; then
        reason="warns"
    fi
    if [ -z "$reason" ]; then
        printf "ok    %-22s %s\n" "$crate" "$label"
        return
    fi
    printf "FAIL  %-22s %s (%s)\n" "$crate" "$label" "$reason"
    { grep -E -A3 '^(error|warning)' <<<"$log" || true; } | sed -n '1,40p' | sed 's/^/        /'
    FAILURES+=("$crate: $label, $reason (cargo check -p $crate --lib $*)")
}

# The GPUI Fast-only form's tree (see the header): fails where it lists one
# of GPUI_PRE_ENGINE_CRATES or cannot be read.
gpui_fast_only_tree() {
    local label="GPUI Fast alone: no default engine crate in the tree"
    local tree status=0 found
    local -a target_flags=()
    local target
    for target in "${GPUI_FAST_ONLY_TARGETS[@]}"; do
        target_flags+=(--target "$target")
    done
    TOTAL=$((TOTAL + 1))
    tree=$(cargo tree -p native-theme-gpui --no-default-features --features gpui-fast -e normal \
        --prefix none "${target_flags[@]}" 2>&1) || status=$?
    if [ "$status" -ne 0 ]; then
        printf "FAIL  %-22s %s (cargo tree fails)\n" native-theme-gpui "$label"
        sed -n '1,40p' <<<"$tree" | sed 's/^/        /'
        FAILURES+=("native-theme-gpui: $label, cargo tree fails")
        return
    fi
    found=$(awk '{print $1}' <<<"$tree" | grep -xF -f <(printf "%s\n" "${GPUI_PRE_ENGINE_CRATES[@]}") \
        | sort -u | paste -sd' ' - || true)
    if [ -z "$found" ]; then
        printf "ok    %-22s %s\n" native-theme-gpui "$label"
        return
    fi
    printf "FAIL  %-22s %s (it holds %s)\n" native-theme-gpui "$label" "$found"
    FAILURES+=("native-theme-gpui: $label, it holds $found (cargo tree -p native-theme-gpui --no-default-features --features gpui-fast -e normal --prefix none ${target_flags[*]})")
}

for crate in $CRATES; do
    features=$(printf "%s" "$METADATA" \
        | jq -r --arg name "$crate" \
            '.packages[] | select(.name == $name) | .features | keys[] | select(. != "default")')
    switches=$(backend_switches "$crate")
    engine=$(engine_feature "$crate")
    if [ -z "$engine" ]; then
        check "$crate" "no default features" --no-default-features
    else
        check "$crate" "no default features" --no-default-features --features "$engine"
    fi
    for feature in $features; do
        if [ -z "$engine" ] || grep -qxF "$feature" <<<"$switches"; then
            check "$crate" "feature $feature alone" --no-default-features --features "$feature"
        elif [ "$feature" != "$engine" ]; then
            check "$crate" "feature $feature alone" --no-default-features --features "$engine,$feature"
        fi
    done
    if [ -z "$switches" ]; then
        check "$crate" "all features" --all-features
    else
        all=$(printf "%s\n" $features | grep -vxF -f <(printf "%s\n" $switches) | paste -sd, -)
        check "$crate" "all features but $switches" --no-default-features --features "$all"
    fi
    if [ -n "$engine" ]; then
        all=$(printf "%s\n" $features | grep -vxF "$engine" | paste -sd, -)
        check "$crate" "all features but $engine" --no-default-features --features "$all"
    fi
    if [ "$crate" = native-theme-gpui ]; then
        check "$crate" "default features, gpui-kit's own gpui-fast" --features gpui-kit/gpui-fast,gpui-kit/component
        gpui_fast_only_tree
    fi
done

echo
if [ "${#FAILURES[@]}" -eq 0 ]; then
    echo "All $TOTAL feature combinations build without warnings."
    exit 0
fi
echo "${#FAILURES[@]} of $TOTAL feature combinations fail:"
for failure in "${FAILURES[@]}"; do
    echo "  $failure"
done
exit 1
