#!/usr/bin/env bash
# Tested-compatible upstream versions: docs/COMPATIBILITY.toml
#
# Each connector's README states the upstream set it has been verified
# against. The claim is only worth what the run behind it was, so the run is
# here:
#
#   update_compatibility.sh run [gpui|iced|egui]  resolve the newest upstream release on a
#                                         throwaway lockfile, run that connector's
#                                         gates on it, and -- only if they all pass
#                                         -- stamp docs/COMPATIBILITY.toml with the
#                                         versions the lockfile ended up with and
#                                         rewrite the README's Verified line from it
#   update_compatibility.sh run --stale [gpui|iced|egui]
#                                         the same, but only for the connectors whose
#                                         claim `check` finds stale; none is no error
#   update_compatibility.sh check                 exit 0 if the stamp exists, is
#                                         well-formed, and each connector's sources
#                                         are the ones it was verified from; exit 1
#                                         with a message on stdout otherwise
#   update_compatibility.sh hash <connector>      print a connector's sources hash at HEAD
#   update_compatibility.sh --self-test           run all of these in a synthetic
#                                         repository, its cargo a stub
#
# The hash covers the git object ids of that connector's Cargo.toml, src,
# examples and tests (for egui also mapping.toml, the manifest its showcase
# embeds, and the egui widgets crate's Cargo.toml and src, which its showcase
# draws with and its gates test; for iced also contract-homes.toml and the files
# of the other two showcases that its showcase embeds), and for every connector
# of what its gates build it with: native-theme (its tests too, whose fixtures
# the connectors' tests read), tools/showcase-support, tools/test-fixtures,
# docs/showcase-elements.toml, the workspace's Cargo.toml and Cargo.lock. The
# self-test looks for a file the sources compile in and the hash leaves out. A
# connector whose sources or whose core have
# changed has not been verified, the rule scripts/update_provenance.sh applies
# to the sources its screenshots came from. So a change of the core or of the
# lockfile makes all three claims stale. `git rev-parse HEAD:<path>` yields a tree or blob id, so `check` works
# on a depth-1 checkout and needs no network.
#
# There is deliberately no `write` verb. A stamp written without the run it
# names would be exactly the unchecked claim this script exists to remove.
#
# `run` needs the network and mutates Cargo.lock; the committed lockfile pins
# the floors, which is what CI tests with --locked, so it is restored
# unconditionally on the way out. So it does not share its tree with another
# build; a release starts it beside CI on the pushed commit, not after CI, as
# the two test different lockfiles and neither needs the other. Neither CI nor the nightly dependency canary
# runs `run` -- the canary tests the newest upstream its own way.
set -euo pipefail

ROOT=$(git rev-parse --show-toplevel)
STAMP_REL="docs/COMPATIBILITY.toml"
STAMP="$ROOT/$STAMP_REL"
CONNECTORS=(gpui iced egui)

cd "$ROOT"

# The crate a connector shorthand names, and the order the stamp's tables keep.
crate_of() {
    case "$1" in
        gpui) echo native-theme-gpui ;;
        iced) echo native-theme-iced ;;
        egui) echo native-theme-egui ;;
        *) return 1 ;;
    esac
}

# The upstream family whose newest release the run resolves: every crate that
# a break in this connector could come from, including the ones it reaches
# through another (gpui-kit-assets through gpui-kit, iced_core through iced).
family_of() {
    case "$1" in
        # Official GPUI's crates: those the connector's default tree holds on
        # Linux, macOS and Windows (`cargo tree`, GPUI Kit 1.0.0); not
        # gpui_platform_web, which the workspace patches with the copy in
        # tools/vendored. The gpui-fast crates: GPUI Kit's GPUI Fast core and
        # its platform layer, which the connector's `gpui-fast` feature builds
        # on.
        gpui) echo "gpui gpui-macros gpui-pre-macros gpui_derive_refineable gpui_http_client gpui_platform gpui_platform_apple gpui_platform_linux gpui_platform_macos gpui_platform_windows gpui_refineable gpui_renderer_d3d11 gpui_renderer_wgpu gpui_scheduler gpui_shared_string gpui_sum_tree gpui_util gpui-base gpui-component gpui-fast gpui-fast-apple gpui-fast-d3d11 gpui-fast-ios gpui-fast-linux gpui-fast-macos gpui-fast-macros gpui-fast-platform gpui-fast-scheduler gpui-fast-web gpui-fast-wgpu gpui-fast-windows gpui-kit gpui-kit-assets" ;;
        iced) echo "iced iced_aw iced_core iced_futures iced_test iced_widget" ;;
        egui) echo "ecolor eframe egui egui-wgpu egui-winit egui_extras egui_kittest emath epaint epaint_default_fonts kittest" ;;
        *) return 1 ;;
    esac
}

# The paths whose content the verdict is about.
source_paths() {
    local dir="connectors/$(crate_of "$1")"
    case "$1" in
        # The showcase embeds `mapping.toml` and draws with the egui widgets
        # crate, which depends on egui too and which gates_egui tests.
        egui) printf '%s\n' "$dir/Cargo.toml" "$dir/src" "$dir/examples" "$dir/tests" \
                  "$dir/mapping.toml" \
                  connectors/native-theme-egui-widgets/Cargo.toml \
                  connectors/native-theme-egui-widgets/src ;;
        # The showcase embeds `contract-homes.toml`, and its tests the other
        # two showcases' Basic pages, whose arrangement they compare.
        iced) printf '%s\n' "$dir/Cargo.toml" "$dir/src" "$dir/examples" "$dir/tests" \
                  "$dir/contract-homes.toml" \
                  connectors/native-theme-gpui/examples/showcase-gpui/demo.rs \
                  connectors/native-theme-gpui/examples/showcase-gpui/pages/basic.rs \
                  connectors/native-theme-gpui/examples/showcase-gpui/pages/mod.rs \
                  connectors/native-theme-egui/examples/showcase-egui/pages/basic.rs ;;
        *)    printf '%s\n' "$dir/Cargo.toml" "$dir/src" "$dir/examples" "$dir/tests" ;;
    esac
    # What every connector's gates build it with; tools/showcase-support embeds
    # the list of the showcases' elements.
    printf '%s\n' Cargo.toml Cargo.lock native-theme/Cargo.toml native-theme/build.rs \
        native-theme/icons native-theme/src native-theme/tests \
        tools/showcase-support tools/test-fixtures docs/showcase-elements.toml
}

readme_of() {
    echo "connectors/$(crate_of "$1")/README.md"
}

sources_hash() {
    local connector="$1" rev="${2:-HEAD}" p id ids=""
    while read -r p; do
        id=$(git -C "$ROOT" rev-parse --verify --quiet "$rev:$p") || {
            echo "update_compatibility: $p not found at $rev" >&2
            return 1
        }
        ids+="$id"$'\n'
    done < <(source_paths "$connector")
    printf '%s' "$ids" | sha256sum | cut -d' ' -f1
}

# ── The stamp ────────────────────────────────────────────────────────────────

# One table of the stamp, its sub-tables included, as it stands on disk.
stamp_block() {
    [ -f "$STAMP" ] || return 0
    awk -v head="[$1]" -v prefix="[$1." '
        substr($0, 1, 1) == "[" { inside = ($0 == head || index($0, prefix) == 1) }
        inside { print }
    ' "$STAMP"
}

stamp_field() {
    stamp_block "$1" | sed -n "s/^$2 = \"\(.*\)\"/\1/p" | head -1
}

# `Verified against a 1, b 2 and c 3 on <date>.` -- the sentence the README
# carries between its compat markers, and the one the connectors' own
# `src/compat.rs` renders from this stamp to check that it has not been
# edited by hand.
verified_sentence() {
    printf '%s' "$1" | awk -v date="$2" '
        {
            gsub(/"/, "")
            sub(/ = /, " ")
            pairs[n++] = $0
        }
        END {
            for (i = 0; i < n; i++) {
                if (i == 0)          out = pairs[i]
                else if (i == n - 1) out = out " and " pairs[i]
                else                 out = out ", " pairs[i]
            }
            printf "Verified against %s on %s.\n", out, date
        }'
}

write_stamp() {
    local crate="$1" commit="$2" today="$3" hash="$4" versions="$5"
    local fresh blocks=() name block
    fresh=$(printf '[%s]\ncommit = "%s"\ngenerated = "%s"\nsources = "%s"\n\n[%s.verified]\n%s' \
        "$crate" "$commit" "$today" "$hash" "$crate" "$versions")
    # Read the other connectors' blocks before the redirection below truncates
    # the file: a run is about one connector and leaves the others' claims as
    # it found them.
    for name in native-theme-gpui native-theme-iced native-theme-egui; do
        if [ "$name" = "$crate" ]; then
            blocks+=("$fresh")
            continue
        fi
        block=$(stamp_block "$name")
        if [ -n "$block" ]; then
            blocks+=("$block")
        fi
    done
    mkdir -p "$(dirname "$STAMP")"
    {
        cat <<'EOF'
# Upstream versions each connector has been verified against.
#
# Written by `scripts/update_compatibility.sh run`, which resolves the newest upstream
# release of a connector's family on a throwaway lockfile, runs that
# connector's tests, clippy, documentation and the widget-coverage script on
# it, and records what the lockfile resolved only when every one of them
# passed. Read by scripts/check_release.sh and by each connector's own
# `src/compat.rs`, which requires the README's Verified line to be this file's.
#
# `sources` is a SHA-256 over the git object ids of that connector's
# Cargo.toml, src, examples and tests (for egui also mapping.toml, the manifest
# its showcase embeds, and the egui widgets crate's Cargo.toml and src) and of
# what every connector is built with: native-theme, tools/showcase-support,
# tools/test-fixtures, the workspace's Cargo.toml and Cargo.lock. A connector
# one of whose sources has changed has not been verified, whatever this file
# says about the set.
# Do not edit by hand.
EOF
        for block in "${blocks[@]}"; do
            printf '\n%s\n' "$block"
        done
    } >"$STAMP"
}

write_readme() {
    local connector="$1" versions="$2" today="$3"
    local file sentence
    file="$ROOT/$(readme_of "$connector")"
    if ! grep -q '^<!-- compat:begin -->$' "$file" ||
        ! grep -q '^<!-- compat:end -->$' "$file"; then
        echo "update_compatibility: $(readme_of "$connector") carries no <!-- compat:begin --> / <!-- compat:end --> markers to write the Verified line between" >&2
        exit 1
    fi
    sentence=$(verified_sentence "$versions" "$today")
    awk -v line="$sentence" '
        $0 == "<!-- compat:begin -->" { print; print line; inside = 1; next }
        $0 == "<!-- compat:end -->"   { inside = 0 }
        !inside { print }
    ' "$file" >"$file.new"
    mv "$file.new" "$file"
}

# ── The run ──────────────────────────────────────────────────────────────────

LOCK_BACKUP=""
CURRENT_CRATE=""

restore_lock() {
    if [ -n "$LOCK_BACKUP" ] && [ -f "$LOCK_BACKUP" ]; then
        cp "$LOCK_BACKUP" "$ROOT/Cargo.lock"
        rm -f "$LOCK_BACKUP"
        LOCK_BACKUP=""
    fi
}

run_gate() {
    local label="$1"
    shift
    printf '  → %s\n' "$label"
    if ! "$@"; then
        echo "update_compatibility: $CURRENT_CRATE is NOT verified: $label failed on the updated lockfile" >&2
        exit 1
    fi
}

verify_clean() {
    local connector="$1" paths=() p dirty
    while read -r p; do paths+=("$p"); done < <(source_paths "$connector")
    dirty=$(git -C "$ROOT" status --porcelain -- "${paths[@]}")
    if [ -n "$dirty" ]; then
        echo "update_compatibility: uncommitted changes in $(crate_of "$connector")'s sources; the stamp records what HEAD holds, so commit them first:" >&2
        printf '%s\n' "$dirty" | head -10 >&2
        exit 1
    fi
}

# The version the lockfile resolved for a crate.
lock_version() {
    awk -F' = ' -v want="\"$1\"" '
        $1 == "name"                      { package = $2 }
        $1 == "version" && package == want { gsub(/"/, "", $2); print $2; exit }
    ' "$ROOT/Cargo.lock"
}

gates_gpui() {
    run_gate "tests (native, watch)" cargo test -p native-theme-gpui --locked --features native,watch
    run_gate "tests (gpui-fast, native, watch)" \
        cargo test -p native-theme-gpui --locked --features gpui-fast,native,watch --all-targets
    run_gate "clippy (native, watch)" \
        cargo clippy -p native-theme-gpui --all-targets --locked --features native,watch -- -D warnings
    run_gate "documentation" env -u CARGO_ENCODED_RUSTDOCFLAGS RUSTDOCFLAGS="-D warnings" \
        cargo doc -p native-theme-gpui --no-deps --locked
    run_gate "widget coverage" python3 scripts/check_widget_coverage.py
}

gates_iced() {
    run_gate "tests" cargo test -p native-theme-iced --locked
    run_gate "tests (no default features)" \
        cargo test -p native-theme-iced --locked --no-default-features
    run_gate "tests (iced_aw, watch, native)" \
        cargo test -p native-theme-iced --locked --features iced_aw,watch,native
    run_gate "clippy" \
        cargo clippy -p native-theme-iced --all-targets --all-features --locked -- -D warnings
    run_gate "documentation" env -u CARGO_ENCODED_RUSTDOCFLAGS RUSTDOCFLAGS="-D warnings" \
        cargo doc -p native-theme-iced --no-deps --locked
    run_gate "documentation (all features)" env -u CARGO_ENCODED_RUSTDOCFLAGS RUSTDOCFLAGS="-D warnings" \
        cargo doc -p native-theme-iced --no-deps --locked --all-features
    run_gate "widget coverage" python3 scripts/check_widget_coverage.py
}

gates_egui() {
    run_gate "tests" cargo test -p native-theme-egui --locked
    run_gate "tests (no default features)" \
        cargo test -p native-theme-egui --locked --no-default-features
    run_gate "tests (all features)" cargo test -p native-theme-egui --locked --all-features
    run_gate "clippy" \
        cargo clippy -p native-theme-egui --all-targets --all-features --locked -- -D warnings
    run_gate "documentation" env -u CARGO_ENCODED_RUSTDOCFLAGS RUSTDOCFLAGS="-D warnings" \
        cargo doc -p native-theme-egui --no-deps --locked
    run_gate "documentation (all features)" env -u CARGO_ENCODED_RUSTDOCFLAGS RUSTDOCFLAGS="-D warnings" \
        cargo doc -p native-theme-egui --no-deps --locked --all-features
    run_gate "widgets crate: tests (no features)" \
        cargo test -p native-theme-egui-widgets --locked --no-default-features
    run_gate "widgets crate: tests (all features)" \
        cargo test -p native-theme-egui-widgets --locked --all-features
    run_gate "widgets crate: clippy" \
        cargo clippy -p native-theme-egui-widgets --all-targets --all-features --locked -- -D warnings
    run_gate "widgets crate: documentation" env -u CARGO_ENCODED_RUSTDOCFLAGS RUSTDOCFLAGS="-D warnings" \
        cargo doc -p native-theme-egui-widgets --no-deps --locked --all-features
    run_gate "widget coverage" python3 scripts/check_widget_coverage.py
}

run_connector() {
    local connector="$1" crate update_args=() c version versions="" hash commit today
    crate=$(crate_of "$connector")
    CURRENT_CRATE="$crate"
    verify_clean "$connector"

    printf '== %s: the newest %s upstream ==\n' "$crate" "$connector"
    LOCK_BACKUP=$(mktemp)
    cp "$ROOT/Cargo.lock" "$LOCK_BACKUP"

    for c in $(family_of "$connector"); do update_args+=(-p "$c"); done
    if ! cargo update "${update_args[@]}"; then
        echo "update_compatibility: cargo update failed. The run resolves the newest upstream release and needs the registry; it is never skipped, because a claim made offline would be about the versions already in the lockfile." >&2
        exit 1
    fi

    "gates_$connector"

    # The versions the gates actually ran against, read out of the throwaway
    # lockfile -- never from the registry, and never typed.
    for c in $(family_of "$connector"); do
        version=$(lock_version "$c")
        if [ -z "$version" ]; then
            echo "update_compatibility: $c is not in Cargo.lock, so the run cannot say which version it verified" >&2
            exit 1
        fi
        versions+="$c = \"$version\""$'\n'
    done

    hash=$(sources_hash "$connector" HEAD)
    commit=$(git -C "$ROOT" rev-parse HEAD)
    today=$(date -u +%Y-%m-%d)
    write_stamp "$crate" "$commit" "$today" "$hash" "$versions"
    write_readme "$connector" "$versions" "$today"
    restore_lock

    printf '%s verified: %s\n' "$crate" "$(verified_sentence "$versions" "$today")"
    printf 'wrote %s and %s (commit %s, sources %s)\n\n' \
        "$STAMP_REL" "$(readme_of "$connector")" "${commit:0:7}" "${hash:0:12}"
}

# Why a connector's claim does not hold at HEAD, in words; nothing where it
# does.
claim_problem() {
    local connector="$1" crate recorded generated pairs current
    crate=$(crate_of "$connector")
    recorded=$(stamp_field "$crate" sources)
    generated=$(stamp_field "$crate" generated)
    pairs=$(stamp_block "$crate.verified" | grep -c ' = "' || true)
    if [ -z "$recorded" ] || [ -z "$generated" ] || [ "$pairs" -eq 0 ]; then
        echo "$crate has no verified set in $STAMP_REL"
        return
    fi
    current=$(sources_hash "$connector" HEAD)
    if [ "$recorded" != "$current" ]; then
        echo "$crate or what it is built with has changed since it was verified on $generated"
    fi
}

cmd_run() {
    local stale_only="" problem
    if [ "${1:-}" = "--stale" ]; then
        stale_only=1
        shift
    fi
    local requested=("$@") connector
    if [ ${#requested[@]} -eq 0 ]; then
        requested=("${CONNECTORS[@]}")
    fi
    for connector in "${requested[@]}"; do
        if ! crate_of "$connector" >/dev/null; then
            echo "update_compatibility: unknown connector '$connector' (gpui, iced, egui)" >&2
            exit 2
        fi
    done
    trap restore_lock EXIT INT TERM
    for connector in "${requested[@]}"; do
        if [ -n "$stale_only" ]; then
            # Uncommitted changes are not in the hash: refused, not passed over.
            verify_clean "$connector"
            problem=$(claim_problem "$connector")
            if [ -z "$problem" ]; then
                printf '%s: verified on %s, unchanged since; not run\n' \
                    "$(crate_of "$connector")" "$(stamp_field "$(crate_of "$connector")" generated)"
                continue
            fi
            printf '%s\n' "$problem"
        fi
        run_connector "$connector"
    done
}

cmd_check() {
    if [ ! -f "$STAMP" ]; then
        echo "no $STAMP_REL: no connector states an upstream set it has been verified against; run ./scripts/update_compatibility.sh run"
        return 1
    fi
    local connector crate problem stale=() verified=()
    for connector in "${CONNECTORS[@]}"; do
        crate=$(crate_of "$connector")
        problem=$(claim_problem "$connector")
        if [ -n "$problem" ]; then
            stale+=("$problem")
        else
            verified+=("$crate $(stamp_field "$crate" generated)")
        fi
    done
    if [ ${#stale[@]} -eq 0 ]; then
        echo "connectors verified against their upstream sets (${verified[*]})"
        return 0
    fi
    local joined
    joined=$(printf '%s; ' "${stale[@]}")
    echo "compatibility claims are stale: ${joined%; }. ./scripts/update_compatibility.sh run --stale re-verifies and refreshes them"
    return 1
}

cmd_hash() {
    if ! crate_of "${1:-}" >/dev/null 2>&1; then
        echo "usage: $0 hash <gpui|iced|egui>" >&2
        exit 2
    fi
    sources_hash "$1" HEAD
}

# ── Self-test ────────────────────────────────────────────────────────────────

# The files that the sources of connector $2 in the tree $1 compile in and
# `source_paths` does not name, one a line; a macro whose path is no literal
# too, as it cannot be followed. Left out: the READMEs, compiled as doctests
# alone, whose Verified line a run rewrites; the stamp, which a run writes; the
# capture script, read by a test of tools/showcase-support that no gate runs;
# `concat!(env!(..` paths, which a build script's output holds.
unlisted() {
    # shellcheck disable=SC2046  # no path holds a space
    python3 -I - "$1" $(source_paths "$2") <<'EOF'
import re
import sys
from pathlib import Path

root = Path(sys.argv[1]).resolve()
listed = [root / path for path in sys.argv[2:]]
apart = {root / "docs/COMPATIBILITY.toml", root / "scripts/capture_window.sh"}
embeds = re.compile(r'(?:\binclude(?:_str|_bytes|_dir)?!\s*\(|#\[path\s*=)\s*(?!concat!\(env!\()(?:"([^"]*)"|(\S*))')
found = {path.parent / "build.rs" for path in listed if path.name == "Cargo.toml" and (path.parent / "build.rs").exists()}
for source in sorted(file for path in listed if path.is_dir() for file in path.rglob("*.rs")):
    for literal, other in embeds.findall(source.read_text(encoding="utf-8")):
        if literal:
            found.add((source.parent / literal).resolve())
        else:
            print(f"{source.relative_to(root)}: {other}")
for file in sorted(found - apart):
    if file.name != "README.md" and not any(file.is_relative_to(path) for path in listed):
        print(file.relative_to(root))
EOF
}

# The files of the three connectors' sources that the stamped paths of
# update_provenance.sh, given one a line in $1, leave out, one a line. Left out
# on purpose: the crates' tests and tools/test-fixtures, of which no screenshot
# is taken.
unstamped() {
    local stamped=() paths=() p
    while read -r p; do stamped+=("$p"); done <<<"$1"
    while read -r p; do paths+=("$p"); done < <(for p in "${CONNECTORS[@]}"; do source_paths "$p"; done)
    LC_ALL=C comm -23 <(git -C "$ROOT" ls-files -- "${paths[@]}" | LC_ALL=C sort) \
        <(git -C "$ROOT" ls-files -- "${stamped[@]}" | LC_ALL=C sort) \
        | grep -vE '^(native-theme|connectors/[^/]+)/tests/|^tools/test-fixtures/' || true
}

# This script in a synthetic repository of the three connectors, with a cargo
# that only records its calls: which connectors a run verifies, what it leaves
# after a pass and after a failure.
self_test() {
    local self work repo calls failures=0 connector p c out stamped
    self="$ROOT/scripts/update_compatibility.sh"
    work=$(mktemp -d)
    # shellcheck disable=SC2064  # the path is fixed when the trap is set
    trap "rm -rf $(printf %q "$work")" EXIT
    repo="$work/repo"
    calls="$work/calls"
    mkdir -p "$work/bin" "$repo/scripts" "$repo/docs"

    expect() {
        # $1 = label, $2 = got, $3 = wanted
        if [ "$2" != "$3" ]; then
            printf '  FAIL %s: got %s, wanted %s\n' "$1" "$2" "$3"
            failures=$((failures + 1))
        fi
    }
    # The encoded variables are set, as a caller's environment may have them:
    # Cargo reads them in place of the gates' own flags.
    synthetic() {
        (cd "$repo" && PATH="$work/bin:$PATH" STUB_CALLS="$calls" \
            CARGO_ENCODED_RUSTFLAGS='' CARGO_ENCODED_RUSTDOCFLAGS='' bash "$self" "$@" 2>&1)
    }
    commit() {
        git -C "$repo" add -A
        git -C "$repo" -c user.name=t -c user.email=t@localhost -c commit.gpgsign=false \
            commit -q --no-verify -m "$1"
    }
    # The connectors the recorded cargo calls name, in order.
    verified_by() {
        local found=""
        [ ! -f "$calls" ] || found=$(grep -oE 'native-theme-(gpui|iced|egui)( |$)' "$calls" \
            | tr -d ' ' | uniq | paste -sd' ' -)
        printf '%s' "${found:-none}"
    }

    cat >"$work/bin/cargo" <<'EOF'
#!/usr/bin/env bash
printf '%s\n' "$*" >>"$STUB_CALLS"
if [ "$1" = update ]; then
    echo "# updated" >>Cargo.lock
fi
if [ "$1" = doc ] && { [ "${RUSTDOCFLAGS-}" != "-D warnings" ] || [ -n "${CARGO_ENCODED_RUSTDOCFLAGS+set}" ]; }; then
    echo "$*: documents without -D warnings" >>"$STUB_CALLS.undenied"
fi
case " $* " in
    *" ${STUB_FAILS:-none} "*) exit 1 ;;
esac
EOF
    chmod +x "$work/bin/cargo"
    echo "" >"$repo/scripts/check_widget_coverage.py"
    for connector in "${CONNECTORS[@]}"; do
        while read -r p; do
            case "$p" in
                Cargo.lock) ;;
                *.toml | *.rs) mkdir -p "$repo/$(dirname "$p")" && echo "# $p" >"$repo/$p" ;;
                *) mkdir -p "$repo/$p" && echo "$p" >"$repo/$p/file" ;;
            esac
        done < <(source_paths "$connector")
        printf '<!-- compat:begin -->\nold\n<!-- compat:end -->\n' >"$repo/$(readme_of "$connector")"
        for c in $(family_of "$connector"); do
            printf '[[package]]\nname = "%s"\nversion = "1.0.0"\n\n' "$c" >>"$repo/Cargo.lock"
        done
    done
    git -C "$repo" init -q
    commit start

    synthetic check >/dev/null && expect "check without a stamp" passes fails
    out=$(synthetic run) || expect "run" "$out" "exit 0"
    expect "run verifies every connector" "$(verified_by)" "native-theme-gpui native-theme-iced native-theme-egui"
    expect "documentation that denies no warning" \
        "$(if [ -f "$calls.undenied" ]; then cat "$calls.undenied"; fi)" ""
    expect "run restores Cargo.lock" "$(git -C "$repo" status --porcelain -- Cargo.lock)" ""
    expect "run rewrites the README" \
        "$(grep -c '^Verified against' "$repo/$(readme_of iced)")" 1
    commit verified
    out=$(synthetic check) || expect "check after a run" "$out" "exit 0"

    rm -f "$calls"
    out=$(synthetic run --stale) || expect "run --stale, none stale" "$out" "exit 0"
    expect "run --stale with no stale claim runs nothing" "$(verified_by)" none

    echo changed >>"$repo/connectors/native-theme-iced/src/file"
    synthetic run --stale >/dev/null && expect "run --stale with uncommitted sources" passes fails
    commit changed
    out=$(synthetic check) && expect "check after a change" passes fails
    expect "check names the changed connector" \
        "$(grep -oE 'native-theme-[a-z]+ or what it is built with has changed' <<<"$out")" \
        "native-theme-iced or what it is built with has changed"

    cp "$repo/$STAMP_REL" "$work/stamp"
    STUB_FAILS=clippy synthetic run --stale >/dev/null && expect "a failing gate" passes fails
    expect "a failing gate leaves the stamp" "$(cmp "$repo/$STAMP_REL" "$work/stamp" && echo same)" same
    expect "a failing gate restores Cargo.lock" "$(git -C "$repo" status --porcelain -- Cargo.lock)" ""

    rm -f "$calls"
    out=$(synthetic run --stale) || expect "run --stale, one stale" "$out" "exit 0"
    expect "run --stale verifies the stale connector alone" "$(verified_by)" native-theme-iced
    out=$(synthetic check) || expect "check after run --stale" "$out" "exit 0"

    # What every connector is built with, each part changed alone.
    for p in native-theme/src/file tools/showcase-support/file tools/test-fixtures/file \
        docs/showcase-elements.toml Cargo.toml Cargo.lock; do
        commit "verified before $p"
        echo "# changed" >>"$repo/$p"
        commit "$p alone"
        synthetic check >/dev/null && expect "check after a change of $p alone" passes fails
        rm -f "$calls"
        out=$(synthetic run --stale) || expect "run --stale after a change of $p alone" "$out" "exit 0"
        expect "run --stale after a change of $p alone verifies every connector" \
            "$(verified_by)" "native-theme-gpui native-theme-iced native-theme-egui"
        out=$(synthetic check) || expect "check after that run" "$out" "exit 0"
    done

    for connector in "${CONNECTORS[@]}"; do
        expect "files $connector compiles in and the hash leaves out" "$(unlisted "$ROOT" "$connector")" ""
    done
    stamped=$(bash "$ROOT/scripts/update_provenance.sh" paths)
    expect "the showcases' files the screenshots' stamp leaves out" "$(unstamped "$stamped")" ""
    expect "the screenshots' stamp without the files the showcases embed" \
        "$(unstamped "$(grep -v '\(homes\|elements\|mapping\)\.toml$' <<<"$stamped")" | paste -sd' ' -)" \
        "connectors/native-theme-egui/mapping.toml connectors/native-theme-iced/contract-homes.toml docs/showcase-elements.toml"
    cat >"$repo/connectors/native-theme-iced/examples/a.rs" <<'EOF'
const A: &str = include_str!("../contract-homes.toml");
const B: &[u8] = include_bytes!(
    "../b.bin"
);
const C: Dir = include_dir!(WHERE);
EOF
    touch "$repo/connectors/native-theme-iced/build.rs"
    expect "files planted in iced's sources" "$(unlisted "$repo" iced | paste -sd' ' -)" \
        "connectors/native-theme-iced/examples/a.rs: WHERE); connectors/native-theme-iced/b.bin connectors/native-theme-iced/build.rs"

    if [ "$failures" -ne 0 ]; then
        echo "self-test: $failures failure(s)"
        return 1
    fi
    echo "self-test: every case passes"
}

case "${1:-}" in
    --self-test) self_test ;;
    run)
        shift
        cmd_run "$@"
        ;;
    check) cmd_check ;;
    hash)
        shift
        cmd_hash "${1:-}"
        ;;
    *)
        echo "usage: $0 {run [--stale] [gpui|iced|egui] | check | hash <gpui|iced|egui> | --self-test}" >&2
        exit 2
        ;;
esac
