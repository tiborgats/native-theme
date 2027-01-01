#!/usr/bin/env bash
set -euo pipefail

# Pre-release visual asset pipeline
#
# Triggers CI for macOS/Windows screenshots first, then generates local
# Linux assets in parallel while CI runs, compares the three showcases at rest
# from the layout dumps the Linux screenshots' runs write
# (scripts/check_showcase_parity.py), and finally hands the CI run to
# scripts/generate_assets_finish.sh, which refreshes the compatibility claim
# where it is stale, waits for the run, downloads its screenshots and stamps the
# provenance. A release makes the compatibility run before this script, beside
# CI on the pushed commit (scripts/update_compatibility.sh run --stale), so that
# it finds the claim fresh.
# Where only that part stopped (a CI job no runner took, say), that script
# alone finishes the run; nothing is captured again.
#
# Prerequisites: gh CLI authenticated, spectacle installed (KDE Wayland),
# ImageMagick 7;
# HEAD pushed and the asset sources committed (captures run on HEAD).
#
# Usage: bash scripts/generate_assets_release.sh

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"

RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

ok()   { echo -e "${GREEN}✓${NC} $1"; }
fail() { echo -e "${RED}✗ $1${NC}"; exit 1; }
info() { echo -e "${YELLOW}→${NC} $1"; }

# `set -e` ends the script at the first failing command without a word, and a
# step's script can fail after its last message (its EXIT trap, say); name the
# command and line so a stop is never silent.
trap 'status=$?; echo -e "${RED}✗ Stopped: \`$BASH_COMMAND\` (line $LINENO) exited $status${NC}" >&2' ERR

cd "$PROJECT_ROOT"

# ── Preflight checks ─────────────────────────────────────────────────

echo "=== Pre-release visual asset pipeline ==="
echo ""

info "Checking prerequisites..."
command -v gh >/dev/null 2>&1 || fail "gh CLI not found"
command -v python3 >/dev/null 2>&1 || fail "python3 not found"
# Step 6's scripts/check_showcase_parity.py and the last step's
# scripts/check_widget_coverage.py (update_compatibility.sh run) import tomllib,
# which needs Python 3.11; fail here rather than after the captures.
python3 -c 'import sys; sys.exit(0 if sys.version_info >= (3, 11) else 1)' \
    || fail "python3 is $(python3 -c 'import sys; print("%d.%d" % sys.version_info[:2])') — scripts/check_showcase_parity.py and scripts/check_widget_coverage.py need 3.11+ (tomllib)"
command -v spectacle >/dev/null 2>&1 || fail "spectacle not found (needed for the Linux captures)"
for tool in kscreen-doctor qdbus6 dbus-monitor dbus-send; do
    command -v "$tool" >/dev/null 2>&1 || fail "$tool not found (scripts/capture_window.sh needs it for the Linux captures)"
done
python3 -c "from PIL import Image" 2>/dev/null || fail "Pillow not installed (pip install Pillow)"
# Step 2's generate_gifs_spinners.py rasterizes the spinner SVGs with ImageMagick
# 7's `magick`; fail here rather than after the CI screenshots run was dispatched.
command -v magick >/dev/null 2>&1 || fail "magick (ImageMagick 7) not found (scripts/generate_gifs_spinners.py needs it for the spinner GIFs)"
gh auth status >/dev/null 2>&1 || fail "gh CLI not authenticated"
ok "Prerequisites OK"
echo ""

# ── Step 1: Trigger CI early (runs in parallel with local work) ──────

echo "=== Step 1/7: Trigger macOS & Windows screenshots via CI ==="
echo ""

# Ensure local changes are pushed so CI uses the latest code. The workflow runs
# on the branch of this name on origin, so that branch, as GitHub has it, must
# be HEAD; a branch pushed by an explicit refspec has no upstream (`@{u}`).
info "Checking for unpushed commits..."
LOCAL=$(git rev-parse HEAD)
BRANCH=$(git branch --show-current)
[ -n "$BRANCH" ] || fail "HEAD is detached: check out the branch the captures run on"
REMOTE=$(git ls-remote origin "refs/heads/$BRANCH" | cut -f1)

if [ "$LOCAL" != "$REMOTE" ]; then
    info "origin's $BRANCH is at ${REMOTE:-nothing}, HEAD at $LOCAL."
    fail "Push $BRANCH before running this script (CI needs the latest code)"
fi
ok "Branch is up to date with remote"

info "Checking that the asset sources are committed..."
bash "$SCRIPT_DIR/update_provenance.sh" verify-clean >/dev/null \
    || fail "Uncommitted changes in paths the assets depend on (see: scripts/update_provenance.sh verify-clean); commit or stash them first"
ok "Asset sources match HEAD"

info "Triggering screenshots workflow..."
EXPECTED_SHA="$LOCAL"

# The runs that exist before this one is triggered: an earlier run at the same
# commit (one cancelled, or from a run of this script that stopped) is not ours,
# and the newest run at EXPECTED_SHA is that one until GitHub registers the new.
PREVIOUS_RUNS=$(gh run list --workflow=screenshots.yml --branch="$BRANCH" --limit 50 \
    --json databaseId --jq '[.[].databaseId]')

gh workflow run screenshots.yml --ref "$BRANCH"

# Poll until the new run appears (the fixed-sleep approach races with GitHub's queue)
info "Waiting for workflow run to register..."
RUN_ID=""
for i in $(seq 1 30); do
    RUN_ID=$(gh run list --workflow=screenshots.yml --branch="$BRANCH" --limit 10 \
        --json databaseId,headSha \
        --jq "[.[] | select(.headSha == \"$EXPECTED_SHA\" and (.databaseId | IN($PREVIOUS_RUNS[]) | not))][0].databaseId // empty")
    if [ -n "$RUN_ID" ]; then
        break
    fi
    sleep 2
done

if [ -z "$RUN_ID" ]; then
    fail "Timed out waiting for workflow run at $EXPECTED_SHA to appear"
fi

info "Workflow run: https://github.com/$(gh repo view --json nameWithOwner --jq '.nameWithOwner')/actions/runs/$RUN_ID"
ok "CI workflow triggered (running in background while we generate local assets)"
echo ""

# ── Step 2: Local Linux assets (while CI runs) ──────────────────────

echo "=== Step 2/7: Spinner GIFs ==="
python3 "$SCRIPT_DIR/generate_gifs_spinners.py"
ok "Spinner GIFs generated"
echo ""

# Each Linux screenshot's run also writes its layout dump, at rest, with the
# capture beside it, here, for Step 6's comparison; kept when the comparison
# fails, for the comparator's --merge.
DUMP_DIR=$(mktemp -d)

# linux_screenshots KIND LABEL: Step 3, 4 or 5. A step that fails leaves dumps
# of part of the run, which no comparison reads, so DUMP_DIR is named and
# removed before the script stops.
linux_screenshots() {
    bash "$SCRIPT_DIR/generate_screenshots_$1.sh" "$DUMP_DIR" || {
        rm -rf "$DUMP_DIR"
        fail "$2 Linux screenshots failed (see above); removed the layout dump directory $DUMP_DIR"
    }
    ok "$2 Linux screenshots generated"
    echo ""
}

echo "=== Step 3/7: Iced Linux screenshots ==="
linux_screenshots iced Iced

echo "=== Step 4/7: gpui Linux screenshots ==="
linux_screenshots gpui gpui

echo "=== Step 5/7: egui Linux screenshots ==="
linux_screenshots egui egui

# The three showcases at rest under the six captured presets, element by
# element: sizes, positions and the colours of their captures, each difference
# either within the comparator's rules or listed with its reason in
# docs/showcase-exceptions.toml.
echo "=== Step 6/7: Showcase parity at rest ==="
python3 "$SCRIPT_DIR/check_showcase_parity.py" "$DUMP_DIR" \
    || fail "The showcases differ where docs/showcase-exceptions.toml lists no reason (the dumps and captures are in $DUMP_DIR; scripts/check_showcase_parity.py --merge proposes the exceptions)"
rm -rf "$DUMP_DIR"
ok "The three showcases agree at rest"
echo ""

echo "=== Step 7/7: Theme-switching GIFs (iced + gpui + egui) ==="
bash "$SCRIPT_DIR/generate_gifs_theme_switching.sh"
ok "Theme-switching GIFs generated"
echo ""

bash "$SCRIPT_DIR/generate_assets_finish.sh" "$RUN_ID"
