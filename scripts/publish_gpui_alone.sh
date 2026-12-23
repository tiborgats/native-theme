#!/usr/bin/env bash

# Packages and verifies (--check), or uploads, native-theme-gpui of a commit
# the way crates.io builds it: without the workspace's [patch.crates-io] and
# without the two egui members.
#
# The workspace patches gpui_platform_web with the copy in tools/vendored
# (zed-industries/gpui issue #565, fixed by PR #567, not yet released): its
# exact unicode-properties pin cannot share a lock with egui 0.38's epaint.
# `cargo package` and `cargo publish` of the gpui connector in the workspace
# would verify it against that copy and the lock that holds it; crates.io
# serves the unpatched crate. So the commit is checked out in a worktree of
# its own, the egui members and the patch are taken out of its root
# Cargo.toml, unicode-properties goes back to 0.1.3, and the connector is
# packaged or uploaded from there. The script goes with the copy, when a
# gpui-kit release depends on a fixed gpui_platform_web.
#
# The worktree is target/gpui-alone under the top of the checkout the script
# is run from; what a killed run left there is removed first. The build folder
# Cargo gives the worktree is removed before anything is built (Cargo reuses
# its build of a registry crate of the same version without looking at the
# source) and again at the end, with its parent where that is left empty. A
# build folder shared with the checkout is neither built in nor removed: the
# script stops. On every exit the worktree goes. The checkout itself is never
# edited. Cargo's output passes through unchanged and its exit status is the
# script's, so publish.yml's wrapper still recognises "already exists".
#
# Usage:
#   scripts/publish_gpui_alone.sh [--check] [<commit>]
#
#   --check    `cargo package -p native-theme -p native-theme-gpui`, which
#              verifies both tarballs; nothing is uploaded. Without it,
#              `cargo publish -p native-theme-gpui` (CARGO_REGISTRY_TOKEN).
#   <commit>   the commit to package or upload, HEAD by default; publish.yml
#              runs it on the tag's checkout, and by hand after a failed
#              upload it is the tag (`scripts/publish_gpui_alone.sh v0.8.3`).
#
# Requires git, cargo, jq and python3. Exits with Cargo's status, 1 on a step
# that failed before Cargo ran (the message names it), 2 on a usage error.

set -euo pipefail

check=""
commit=""

usage() {
    sed -n '/^# Usage:/,/usage error\.$/p' "$0" | sed 's/^# \{0,1\}//'
}

while [ $# -gt 0 ]; do
    case "$1" in
        --check) check=1; shift ;;
        -h|--help) usage; exit 0 ;;
        -*) echo "unknown argument: $1" >&2; usage >&2; exit 2 ;;
        *)
            if [ -n "$commit" ]; then
                echo "more than one commit: $commit, $1" >&2
                usage >&2
                exit 2
            fi
            commit="$1"
            shift
            ;;
    esac
done
commit="${commit:-HEAD}"

step="finding the checkout"
top=$(git rev-parse --show-toplevel)
wt="$top/target/gpui-alone"
wt_build=""

remove_worktree() {
    git -C "$top" worktree remove --force --force "$wt" >/dev/null 2>&1 || true
    rm -rf "$wt"
    git -C "$top" worktree prune
}

cleanup() {
    local status=$?
    trap - EXIT
    set +e
    if [ "$status" -ne 0 ]; then
        echo "publish_gpui_alone.sh: stopped at $step (exit $status)" >&2
    fi
    # Out of the worktree before it goes, or every later command warns about
    # its directory.
    cd "$top"
    remove_worktree
    if [ -n "$wt_build" ]; then
        rm -rf "$wt_build"
        # Cargo makes two levels (`<xx>/<hash>`); where the parent is the
        # worktree (no shared build-dir), it is gone already.
        rmdir "$(dirname "$wt_build")" 2>/dev/null || true
    fi
    exit "$status"
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM HUP

step="reading the commit $commit"
git -C "$top" rev-parse --verify --quiet "$commit^{commit}" >/dev/null

step="reading the checkout's build folder"
own_build=$(cd "$top" && cargo metadata --format-version 1 --no-deps | jq -r .build_directory)

step="removing what a killed run left in $wt"
remove_worktree

step="adding the worktree $wt"
git -C "$top" worktree add --detach "$wt" "$commit" >/dev/null
cd "$wt"

step="reading the worktree's build folder"
b=$(cargo metadata --format-version 1 --no-deps | jq -r .build_directory)
step="checking the worktree's build folder"
case "$b" in
    /?*/?*) ;;
    *)
        echo "publish_gpui_alone.sh: the worktree's build folder ($b) is not a path to remove" >&2
        exit 1
        ;;
esac
if [ "$b" = "$own_build" ]; then
    echo "publish_gpui_alone.sh: the worktree's build folder ($b) is the checkout's own; a shared build folder is neither built in nor removed" >&2
    exit 1
fi
wt_build=$b
echo "publish_gpui_alone.sh: worktree $wt, its build folder $wt_build"

step="removing the worktree's build folder before the build"
rm -rf "$wt_build"

step="taking the egui members and [patch.crates-io] out of the worktree's Cargo.toml"
python3 -I - <<'EOF'
import re, sys

with open("Cargo.toml") as f:
    text = f.read()
out, skip = [], False
found = {"connectors/native-theme-egui": False, "connectors/native-theme-egui-widgets": False, "[patch.crates-io]": False}
for line in text.splitlines(keepends=True):
    if skip and line.startswith("["):
        skip = False
    if line.strip() == "[patch.crates-io]":
        found["[patch.crates-io]"] = True
        skip = True
    if skip:
        continue
    member = re.fullmatch(r'\s*"(connectors/native-theme-egui(?:-widgets)?)",\s*', line)
    if member:
        found[member.group(1)] = True
        continue
    out.append(line)
missing = [name for name, seen in found.items() if not seen]
if missing:
    sys.exit("publish_gpui_alone.sh: the workspace manifest does not hold " + ", ".join(missing))
with open("Cargo.toml", "w") as f:
    f.write("".join(out))
EOF

step="cargo update -p unicode-properties --precise 0.1.3"
cargo update -p unicode-properties --precise 0.1.3

if [ -n "$check" ]; then
    # cargo package unpacks each packaged workspace crate into a local-registry
    # source cache (a `-<hash>` directory under $CARGO_HOME/registry/src) and
    # reuses it while the version is unchanged; this version's copies go, as in
    # check_release.sh's packaging step. A fresh machine has no such folder.
    step="removing the local-registry copies of the workspace crates"
    version=$(cargo pkgid -p native-theme | sed 's/.*[@#]//')
    registry_src="${CARGO_HOME:-$HOME/.cargo}/registry/src"
    if [ -d "$registry_src" ]; then
        find "$registry_src" -mindepth 2 -maxdepth 2 -type d \
            -path "*/registry/src/-*/native-theme*-$version" -exec rm -rf {} +
    fi
    step="cargo package -p native-theme -p native-theme-gpui"
    cargo package -p native-theme -p native-theme-gpui --allow-dirty
else
    step="cargo publish -p native-theme-gpui"
    cargo publish -p native-theme-gpui --allow-dirty
fi
step="done"
