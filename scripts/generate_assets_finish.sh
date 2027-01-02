#!/usr/bin/env bash
set -euo pipefail

# The last part of the visual asset pipeline, after the Linux captures of
# scripts/generate_assets_release.sh, which calls it with the screenshots.yml run
# it triggered: while that run goes on, refreshes docs/COMPATIBILITY.toml where
# its stamp is stale (scripts/update_compatibility.sh run --stale), then waits
# for the run, downloads its macOS and Windows screenshots into the
# per-connector docs/assets/ directories and stamps docs/assets/PROVENANCE.toml
# (scripts/update_provenance.sh) with the sources the assets came from.
# scripts/check_release.sh and the crates.io workflow's release gate verify
# both stamps against HEAD.
#
# Run it by hand where the pipeline stopped here: after
# `gh run rerun <run id> --failed` for a job that failed for no fault of the
# commit. The run must have built HEAD, and the Linux captures must be newer
# than it, so they are of the same pipeline run.
#
# Usage: bash scripts/generate_assets_finish.sh <screenshots.yml run id>

RUN_ID="${1:?usage: scripts/generate_assets_finish.sh <screenshots.yml run id>}"

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"
ICED_DIR="$PROJECT_ROOT/connectors/native-theme-iced/docs/assets"
GPUI_DIR="$PROJECT_ROOT/connectors/native-theme-gpui/docs/assets"
EGUI_DIR="$PROJECT_ROOT/connectors/native-theme-egui/docs/assets"
NT_DIR="$PROJECT_ROOT/native-theme/docs/assets"

RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

ok()   { echo -e "${GREEN}✓${NC} $1"; }
fail() { echo -e "${RED}✗ $1${NC}"; exit 1; }
info() { echo -e "${YELLOW}→${NC} $1"; }

# As in generate_assets_release.sh: a stop is never silent.
trap 'status=$?; echo -e "${RED}✗ Stopped: \`$BASH_COMMAND\` (line $LINENO) exited $status${NC}" >&2' ERR

cd "$PROJECT_ROOT"

# ── What the run and the captures are of ─────────────────────────────

EXPECTED_SHA=$(git rev-parse HEAD)
RUN_SHA=$(gh run view "$RUN_ID" --json headSha --jq '.headSha')
if [ "$RUN_SHA" != "$EXPECTED_SHA" ]; then
    fail "CI run built $RUN_SHA but expected $EXPECTED_SHA — refusing to download stale screenshots"
fi
bash "$SCRIPT_DIR/update_provenance.sh" verify-clean >/dev/null \
    || fail "Uncommitted changes in paths the assets depend on (see: scripts/update_provenance.sh verify-clean); commit or stash them first"
RUN_CREATED=$(gh run view "$RUN_ID" --json createdAt --jq '.createdAt')
for dir in "$ICED_DIR" "$GPUI_DIR" "$EGUI_DIR"; do
    older=$(find "$dir" -maxdepth 1 \( -name 'linux-*.png' -o -name 'theme-switching.gif' \) ! -newermt "$RUN_CREATED")
    [ -z "$older" ] || fail "Linux captures older than the CI run (run scripts/generate_assets_release.sh): $older"
done

# ── Refresh the compatibility claim ──────────────────────────────────

# The connector READMEs state the upstream set each has been verified
# against, and a release should not carry a set that was verified before the
# sources it names. Where a connector's sources are the ones it was verified
# from, nothing runs: a release makes the run earlier, beside CI. Otherwise it
# runs here, beside the screenshots run and after the Linux captures, whose
# showcases are built in this tree with the Cargo.lock it swaps for the time:
# it resolves the newest upstream release on a throwaway lockfile, runs the
# connector's gates on it, and rewrites docs/COMPATIBILITY.toml and the
# connector README's Verified line from what it resolved; the committed
# Cargo.lock keeps its floors either way. It fails the script if a connector no
# longer passes on the newest set, which is the answer the release needs before
# the tag, not after it.
info "Verifying the connectors whose compatibility claim is stale..."
bash "$SCRIPT_DIR/update_compatibility.sh" run --stale \
    || fail "A connector is not verified against the newest upstream releases (above). After a fix in a commit of its own, run scripts/generate_assets_release.sh again; where the commit is not at fault, bash scripts/generate_assets_finish.sh $RUN_ID"
ok "docs/COMPATIBILITY.toml and the connector READMEs are of these sources"

# ── Wait for CI to complete ──────────────────────────────────────────

STATUS=$(gh run view "$RUN_ID" --json status,conclusion --jq '"\(.status) \(.conclusion)"')
read -r status conclusion <<< "$STATUS"

if [ "$status" = "completed" ]; then
    if [ "$conclusion" = "success" ]; then
        ok "CI screenshots workflow succeeded"
    else
        fail "CI screenshots workflow failed (conclusion: $conclusion). Check: gh run view $RUN_ID --log-failed; where the commit is not at fault, gh run rerun $RUN_ID --failed, then bash scripts/generate_assets_finish.sh $RUN_ID"
    fi
else
    info "Waiting for CI to complete..."
    MAX_WAIT=180  # 30 minutes (180 iterations * 10s sleep)
    WAIT_COUNT=0
    while true; do
        sleep 10
        WAIT_COUNT=$((WAIT_COUNT + 1))
        if [ "$WAIT_COUNT" -ge "$MAX_WAIT" ]; then
            fail "Timed out waiting for CI after 30 minutes. Check: gh run view $RUN_ID; once it is through, bash scripts/generate_assets_finish.sh $RUN_ID"
        fi
        STATUS=$(gh run view "$RUN_ID" --json status,conclusion --jq '"\(.status) \(.conclusion)"')
        read -r status conclusion <<< "$STATUS"

        if [ "$status" = "completed" ]; then
            if [ "$conclusion" = "success" ]; then
                ok "CI screenshots workflow succeeded"
                break
            else
                echo ""
                fail "CI screenshots workflow failed (conclusion: $conclusion). Check: gh run view $RUN_ID --log-failed; where the commit is not at fault, gh run rerun $RUN_ID --failed, then bash scripts/generate_assets_finish.sh $RUN_ID"
            fi
        fi
    done
fi

# Download macOS and Windows screenshots
info "Downloading macOS and Windows screenshots..."
# Each job's OS-version sidecar, kept for the provenance stamp as
# <toolkit>-<os>.txt, macOS 27's as <toolkit>-golden-gate-macos.txt, which
# the stamp reads as a macOS one too; not an asset, so it goes nowhere under docs/. Made
# before TMPDIR is reassigned: an exported TMPDIR would put it inside the
# download directory, which is removed before the stamp is written.
OS_VERSIONS=$(mktemp -d)
TMPDIR=$(mktemp -d)
gh run download "$RUN_ID" --dir "$TMPDIR"

DOWNLOADED=0
for artifact_dir in "$TMPDIR"/screenshots-iced-macos "$TMPDIR"/screenshots-gpui-macos "$TMPDIR"/screenshots-egui-macos "$TMPDIR"/screenshots-iced-golden-gate-macos "$TMPDIR"/screenshots-gpui-golden-gate-macos "$TMPDIR"/screenshots-egui-golden-gate-macos "$TMPDIR"/screenshots-iced-windows "$TMPDIR"/screenshots-gpui-windows "$TMPDIR"/screenshots-egui-windows; do
    [ -d "$artifact_dir" ] || continue
    base=$(basename "$artifact_dir")   # e.g. screenshots-iced-macos
    case "$base" in
        screenshots-iced-*) dest="$ICED_DIR" ;;
        screenshots-gpui-*) dest="$GPUI_DIR" ;;
        screenshots-egui-*) dest="$EGUI_DIR" ;;
        *) fail "Unexpected artifact dir: $base" ;;
    esac
    mkdir -p "$dest"
    for f in "$artifact_dir"/*.png; do
        [ -f "$f" ] || continue
        cp "$f" "$dest/"
        DOWNLOADED=$((DOWNLOADED + 1))
        echo "  $(basename "$f") → $(realpath --relative-to="$PROJECT_ROOT" "$dest")"
    done
    sidecar=$(find "$artifact_dir" -maxdepth 1 -name '*-os-version.txt' -print -quit)
    if [ -n "$sidecar" ]; then
        cp "$sidecar" "$OS_VERSIONS/${base#screenshots-}.txt"
        echo "  $(basename "$sidecar"): $(tr -d '\r' < "$sidecar")"
    else
        info "$base carries no OS-version sidecar; the stamp has no version from it"
    fi
done

rm -rf "$TMPDIR"

if [ "$DOWNLOADED" -eq 0 ]; then
    fail "No screenshots downloaded from CI"
fi
ok "Downloaded $DOWNLOADED screenshots from CI"

# ── Stamp the provenance ─────────────────────────────────────────────

info "Recording provenance..."
bash "$SCRIPT_DIR/update_provenance.sh" write "$OS_VERSIONS"
rm -rf "$OS_VERSIONS"
ok "docs/assets/PROVENANCE.toml written for $EXPECTED_SHA"

# ── Summary ──────────────────────────────────────────────────────────

echo ""
echo "=== Pre-release assets complete ==="
echo ""
for dir in "$ICED_DIR" "$GPUI_DIR" "$EGUI_DIR" "$NT_DIR"; do
    [ -d "$dir" ] || continue
    rel=$(realpath --relative-to="$PROJECT_ROOT" "$dir")
    count=$(find "$dir" -maxdepth 1 -type f \( -name '*.png' -o -name '*.gif' \) 2>/dev/null | wc -l)
    echo "$rel ($count files):"
    # `ls` with an unmatched glob exits 2; with pipefail + set -e that aborted the
    # script here after all work was done, so the pipeline reported failure.
    find "$dir" -maxdepth 1 -type f \( -name '*.png' -o -name '*.gif' \) -printf '  %f\n' | sort
    echo ""
done

info "Review the assets, then commit: git add docs/assets/PROVENANCE.toml docs/COMPATIBILITY.toml native-theme/docs/assets/ connectors/native-theme-*/docs/assets/ connectors/native-theme-*/README.md && git commit -m 'docs: regenerate visual assets and refresh the compatibility stamp'"
