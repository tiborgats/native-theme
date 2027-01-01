#!/bin/bash

# Releases the workspace version (Cargo.toml's `version`) from its release
# commit, a commit titled `chore(release): vX.Y.Z` that CI passed on, and
# beside it `check_release.sh --beside-ci`, the checks CI does not run:
#
#   1. main fast-forwarded to the release commit, locally and on origin (an
#      open pull request of the release branch shows as merged);
#   2. the tag vX.Y.Z on it, pushed: publish.yml gates the tag and the stamps,
#      runs CI, packages and uploads the crates to crates.io;
#   3. that workflow run watched until it ends;
#   4. every publishable crate checked on crates.io at the version;
#   5. the GitHub release, from the notes file;
#   6. the release branch deleted, locally and on origin, once main holds it
#      and no open pull request comes from it;
#   7. docs.rs waited for until it has built every crate.
#
# Each step looks first whether it is done already and skips it then, so a run
# that stopped (a failed workflow, a closed terminal) is resumed by running
# the script again with the same arguments. After the tag is pushed, the
# release commit is the tag's.
#
# Before anything is changed, the script checks: a tree without tracked
# changes; the release commit's title; the CHANGELOG entry `## [X.Y.Z]` dated
# today, with its `[X.Y.Z]:` link ending in `...vX.Y.Z` (until the tag is
# pushed: the date is the publishing day); the commit on origin; main an ancestor of it; the asset and
# compatibility stamps (what publish.yml's gate checks); the release check for
# known errors (scripts/check_known_errors.py, which the gate runs too) and for
# properties left out without a reason (scripts/check_unstated_properties.py,
# the same) and for texts below WCAG AA's contrast without a judgement
# (scripts/check_contrast.py, the same); a successful CI run on the commit; until the tag is pushed, a pass of `check_release.sh --beside-ci`
# in this clone on the commit (target/check-release-beside-ci holds its id); a tag of the version, where one exists, on that commit; the notes
# file. Then it shows what it will do and waits for the tag to be typed.
#
# Usage:
#   scripts/publish_release.sh --title TEXT --notes FILE [options]
#
#   --title TEXT       the GitHub release's title, e.g.
#                      "native-theme v0.8.0 — a new theme model"
#   --notes FILE       the GitHub release's body (Markdown)
#   --dry-run          the checks only; nothing is changed
#   --yes              no confirmation prompt
#   --docsrs-wait MIN  how long step 7 waits for docs.rs (default 60)
#
# Requires git, gh (logged in), jq, curl, cargo and python3 (3.11 or later).
# Exits 0 when every step is
# done, 1 on a failed check or step (the message says what to do), 2 on a
# usage error.

set -euo pipefail

title=""
notes=""
dry_run=0
assume_yes=0
docsrs_wait_min=60

usage() {
    sed -n '/^# Usage:/,/usage error\.$/p' "$0" | sed 's/^# \{0,1\}//'
}

while [ $# -gt 0 ]; do
    case "$1" in
        --title) title="${2-}"; shift 2 || { usage; exit 2; } ;;
        --notes) notes="${2-}"; shift 2 || { usage; exit 2; } ;;
        --dry-run) dry_run=1; shift ;;
        --yes) assume_yes=1; shift ;;
        --docsrs-wait) docsrs_wait_min="${2-}"; shift 2 || { usage; exit 2; } ;;
        -h|--help) usage; exit 0 ;;
        *) echo "unknown argument: $1" >&2; usage >&2; exit 2 ;;
    esac
done

if [ -z "$title" ] || [ -z "$notes" ]; then
    echo "--title and --notes are required" >&2
    usage >&2
    exit 2
fi
if ! [[ "$docsrs_wait_min" =~ ^[0-9]+$ ]]; then
    echo "--docsrs-wait takes whole minutes, not '$docsrs_wait_min'" >&2
    exit 2
fi

# The notes path is resolved before the cd below, so a relative path means
# the caller's directory.
if [ -f "$notes" ]; then
    notes="$(cd "$(dirname "$notes")" && pwd)/$(basename "$notes")"
fi

user_agent="native-theme-release-script"

die() {
    echo "❌ $*" >&2
    exit 1
}
ok() { echo "✅ $*"; }
skip() { echo "⏭  $*"; }
warn() { echo "⚠  $*"; }
section() { printf '\n── %s ──\n' "$*"; }

for tool in git gh jq curl cargo python3; do
    command -v "$tool" > /dev/null || die "$tool is not installed"
done

cd "$(git rev-parse --show-toplevel)"

# ── Checks ──────────────────────────────────────────────────────────────────

section "Checks"

gh auth status > /dev/null 2>&1 || die "gh is not logged in: run 'gh auth login'"
repo=$(gh repo view --json nameWithOwner -q .nameWithOwner)

# The same reading as publish.yml's gate.
version=$(grep -m1 -E '^version\s*=' Cargo.toml | sed -E 's/.*"([^"]+)".*/\1/')
[ -n "$version" ] || die "no version in Cargo.toml"
tag="v$version"
ok "workspace version $version, tag $tag"

# Every crate that is not `publish = false`, as publish.yml uploads them.
mapfile -t crates < <(cargo metadata --no-deps --format-version 1 \
    | jq -r '.packages[] | select(.publish == null) | .name')
[ "${#crates[@]}" -gt 0 ] || die "cargo metadata lists no publishable crate"
ok "publishable crates: ${crates[*]}"

[ -s "$notes" ] || die "the notes file '$notes' is missing or empty"
ok "notes: $notes"

git fetch --quiet --tags origin || die "git fetch origin failed"

# The object origin's tag names: the commit for a lightweight tag, the tag
# object for an annotated one (peeled to its commit below, from the fetch).
remote_tag_commit=$(git ls-remote origin "refs/tags/$tag" | awk 'NR == 1 { print $1 }')
if [ -n "$remote_tag_commit" ]; then
    commit=$(git rev-parse "$remote_tag_commit^{commit}" 2> /dev/null) \
        || die "origin's $tag names $remote_tag_commit, which this clone lacks"
    ok "origin already has $tag (on ${commit:0:9}): resuming after the tag"
elif git rev-parse -q --verify "refs/tags/$tag" > /dev/null; then
    commit=$(git rev-parse "$tag^{commit}")
    ok "the local tag $tag is on ${commit:0:9}, not pushed yet"
else
    commit=$(git rev-parse HEAD)
    ok "release commit: HEAD (${commit:0:9})"
fi

subject=$(git log -1 --format=%s "$commit")
[ "$subject" = "chore(release): $tag" ] \
    || die "${commit:0:9} is titled '$subject', not 'chore(release): $tag': check out the release commit"
ok "title: $subject"

[ -z "$(git status --porcelain --untracked-files=no)" ] \
    || die "the tree has tracked changes: commit or remove them first"
ok "no tracked changes"

changelog_heading=$(git show "$commit:CHANGELOG.md" | grep -m1 -E "^## \[$version\]" || true)
[ -n "$changelog_heading" ] || die "CHANGELOG.md has no '## [$version]' entry"
git show "$commit:CHANGELOG.md" | grep -q -E "^\[${version//./\\.}\]: https://.*\.\.\.${tag//./\\.}\$" \
    || die "CHANGELOG.md has no '[$version]: https://…...$tag' link: point its compare link at the tag in the release commit"
today=$(date +%F)
if [ -z "$remote_tag_commit" ]; then
    [ "$changelog_heading" = "## [$version] - $today" ] \
        || die "the CHANGELOG entry reads '$changelog_heading', not '## [$version] - $today': date it today in the release commit, push it, and run scripts/check_release.sh --beside-ci while CI runs on it"
    ok "CHANGELOG: $changelog_heading"
else
    ok "CHANGELOG: $changelog_heading (published under that date)"
fi

[ -n "$(git branch -r --contains "$commit")" ] \
    || die "${commit:0:9} is on no branch of origin: push the release branch first"
ok "on origin"

git merge-base --is-ancestor origin/main "$commit" \
    || die "origin/main is not an ancestor of ${commit:0:9}: main cannot be fast-forwarded to it; rebase the release branch on main"
ok "main fast-forwards to it"

# The gate of publish.yml checks the stamps of the tag's commit: checked here
# on the working tree, which is that commit's when HEAD is it.
if [ "$(git rev-parse HEAD)" = "$commit" ]; then
    for script in update_provenance.sh update_compatibility.sh; do
        msg=$(bash "scripts/$script" check) || die "$msg"
        ok "$msg"
    done
else
    skip "stamps: HEAD is not the release commit (resumed run); publish.yml's gate checks them on the tag"
fi

# The release check for known errors (docs/archive/todo_v0.8.3_kde-spec.md §5, item
# 4), before the tag: no open error of this version or an earlier one, every
# fact row of its presets on the list, no entry gone without its closing line,
# the CHANGELOG's count. publish.yml's gate runs it again on the tag. Its
# notes (entries that became a toolkit's, unknown or a wish, closed as no
# longer true, or moved to a later release) are shown here, to go with the
# request to release.
if [ -z "$remote_tag_commit" ] && [ "$(git rev-parse HEAD)" = "$commit" ]; then
    known_errors=$(python3 -I scripts/check_known_errors.py --version "$version" 2>&1) || {
        printf '%s\n' "$known_errors" >&2
        die "known errors of $version are open (above): fix them first; nothing was changed"
    }
    printf '%s\n' "$known_errors" | grep -E '^(note|known errors)' || true
    ok "no known error of $version open"
    unstated=$(python3 -I scripts/check_unstated_properties.py --version "$version" 2>&1) || {
        printf '%s\n' "$unstated" >&2
        die "properties left out by a corrected preset have no reason (above): docs/unstated-properties.toml; nothing was changed"
    }
    ok "every property a corrected preset leaves out has its reason"
    contrast=$(python3 -I scripts/check_contrast.py --version "$version" 2>&1) || {
        printf '%s\n' "$contrast" >&2
        die "texts of a corrected preset below 4.5 are not judged (above): docs/contrast.toml; nothing was changed"
    }
    ok "every text of a corrected preset below 4.5 is judged"
elif [ -n "$remote_tag_commit" ]; then
    skip "known errors: origin has $tag already (resumed run); publish.yml's gate checked them on the tag"
else
    skip "known errors: HEAD is not the release commit (resumed run); publish.yml's gate checks them when $tag is pushed"
fi

ci_ok=$(gh api "repos/$repo/actions/runs?head_sha=$commit&per_page=100" \
    --jq '[.workflow_runs[] | select(.name == "CI" and .conclusion == "success")] | length')
[ "$ci_ok" -gt 0 ] \
    || die "no successful CI run on ${commit:0:9}: wait for it, or see 'gh run list --commit $commit'"
ok "CI passed on it"

# What CI does not run: check_release.sh --beside-ci writes the commit it
# passed on.
beside_ci_record="target/check-release-beside-ci"
if [ -n "$remote_tag_commit" ]; then
    skip "check_release.sh --beside-ci: origin has $tag already (resumed run)"
else
    beside_ci_commit=""
    [ ! -f "$beside_ci_record" ] || beside_ci_commit=$(cat "$beside_ci_record")
    [ "$beside_ci_commit" = "$commit" ] \
        || die "scripts/check_release.sh --beside-ci has not passed on ${commit:0:9} in this clone ($beside_ci_record names ${beside_ci_commit:-no commit}): run it on that commit"
    ok "check_release.sh --beside-ci passed on it"
fi

if [ "$dry_run" = 1 ]; then
    printf '\nThe checks passed; --dry-run changes nothing.\n'
    exit 0
fi

# ── Confirmation ────────────────────────────────────────────────────────────

cat << EOF

This releases native-theme $version:
  main on origin         → ${commit:0:9} ($subject)
  tag $tag              → pushed; publish.yml uploads ${#crates[@]} crates to crates.io
  GitHub release         → "$title"
  release branch         → deleted, locally and on origin
Publishing to crates.io cannot be undone (a version can only be yanked).
EOF
if [ "$assume_yes" != 1 ]; then
    read -r -p "Type $tag to go on: " answer
    [ "$answer" = "$tag" ] || die "not confirmed; nothing was changed"
fi

# ── 1. main ─────────────────────────────────────────────────────────────────

section "1. main"
if [ "$(git rev-parse origin/main)" = "$commit" ]; then
    skip "origin/main is ${commit:0:9} already"
else
    git push origin "$commit:refs/heads/main"
    ok "main is ${commit:0:9} on origin"
fi
# The local main is moved before it is checked out. Checking out the old main
# first puts the previous release's Cargo.lock in the tree for a moment, and an
# editor's background Cargo can then write it back over the new one, as seen on
# 2026-12-13.
if [ "$(git rev-parse main)" != "$commit" ]; then
    if [ "$(git branch --show-current)" = "main" ]; then
        git merge --quiet --ff-only "$commit"
    else
        git fetch --quiet . "$commit:refs/heads/main"
    fi
    ok "local main fast-forwarded"
fi
git switch --quiet main

# ── 2. tag ──────────────────────────────────────────────────────────────────

section "2. tag"
if [ -n "$remote_tag_commit" ]; then
    skip "origin has $tag already"
else
    if ! git rev-parse -q --verify "refs/tags/$tag" > /dev/null; then
        # Lightweight, as every earlier release tag.
        git tag "$tag" "$commit"
    fi
    git push origin "refs/tags/$tag"
    ok "$tag pushed"
fi

# ── 3. publish workflow ─────────────────────────────────────────────────────

section "3. publish workflow"
find_run() {
    gh run list --repo "$repo" --workflow publish.yml --limit 20 \
        --json databaseId,headSha,status,conclusion,url \
        --jq "[.[] | select(.headSha == \"$commit\")][0] // empty"
}
run_json=""
for _ in $(seq 1 30); do
    run_json=$(find_run)
    [ -n "$run_json" ] && break
    sleep 10
done
[ -n "$run_json" ] || die "no publish.yml run on ${commit:0:9} after 5 minutes: see https://github.com/$repo/actions/workflows/publish.yml"
run_id=$(jq -r .databaseId <<< "$run_json")
run_url=$(jq -r .url <<< "$run_json")
echo "run: $run_url"

# GitHub's API answers a 5xx now and then (a 502 broke `gh run watch` on
# 2026-11-30), so each read is tried again before the script gives up; the
# last try shows its error.
gh_read() {
    local out
    for _ in 1 2 3 4; do
        if out=$("$@" 2> /dev/null); then
            printf '%s\n' "$out"
            return 0
        fi
        sleep 20
    done
    "$@"
}

# Polls the run until it is completed, printing the count of finished jobs
# when it changes.
wait_for_run() {
    local view line last=""
    while :; do
        view=$(gh_read gh run view "$run_id" --repo "$repo" --json status,jobs)
        [ "$(jq -r .status <<< "$view")" = "completed" ] && return 0
        line=$(jq -r '"\([.jobs[] | select(.status == "completed")] | length) of \(.jobs | length) jobs done"' <<< "$view")
        if [ -z "$last" ]; then
            echo "waiting for it to end (CI on three platforms, then the uploads)…"
        fi
        if [ "$line" != "$last" ]; then
            echo "   $(date +%H:%M) $line"
            last=$line
        fi
        sleep 60
    done
}

while :; do
    wait_for_run
    run_view=$(gh_read gh run view "$run_id" --repo "$repo" --json conclusion,jobs)
    [ "$(jq -r .conclusion <<< "$run_view")" = "success" ] && break

    # The jobs that did not pass. A job skipped because one it needs did not
    # pass (the Publish job) is not one of them.
    bad=$(jq -c '[.jobs[] | select(.conclusion != "success" and .conclusion != "skipped")]' <<< "$run_view")
    jq -r '.[] | "   \(.conclusion): \(.name)"' <<< "$bad"

    # Two failures that are no fault of the commit, both seen on 2026-11-30,
    # and fixed by running the same jobs again:
    # - a job GitHub cancelled before any of its steps ran never got a runner
    #   (GitHub's annotation: "The job was not acquired by Runner of type
    #   hosted even after multiple attempts", a macOS capacity shortage);
    # - the Publish job alone failed, on crates.io answering an upload with a
    #   5xx (cargo: "the remote server responded with an error (status 500
    #   Internal Server Error)"); a crate already uploaded is skipped on the
    #   rerun.
    reason=""
    if [ "$(jq 'length > 0 and all(.conclusion == "cancelled" and (.steps | length) == 0)' <<< "$bad")" = "true" ]; then
        reason="GitHub gave the job(s) above no runner, so they never started: the commit is not at fault"
    elif [ "$(jq -r 'if length == 1 then .[0].name else "" end' <<< "$bad")" = "Publish" ]; then
        # The run's failed log, of its latest attempt: the Publish job's alone
        # here.
        if gh_read gh run view "$run_id" --repo "$repo" --log-failed \
            | grep -q -E 'responded with an error \(status 5[0-9]{2}'; then
            reason="crates.io answered an upload with a server error (5xx): a fault on its side, not the commit's"
        fi
    fi
    if [ -z "$reason" ]; then
        die "the publish run did not pass: read 'gh run view $run_id --log-failed'; after a fix that needs no new commit, 'gh run rerun $run_id --failed' (an upload that already happened is skipped) and run this script again"
    fi
    warn "$reason"
    if [ "$assume_yes" != 1 ]; then
        read -r -p "Type rerun to run the failed job(s) again (the uploads follow if they pass): " answer
        [ "$answer" = "rerun" ] \
            || die "not rerun; 'gh run rerun $run_id --failed' and this script again resume the release"
    fi
    gh run rerun "$run_id" --repo "$repo" --failed
    ok "rerun requested"
    # The rerun shows in the run's status only after a moment.
    for _ in $(seq 1 12); do
        [ "$(gh_read gh run view "$run_id" --repo "$repo" --json status -q .status)" != "completed" ] && break
        sleep 5
    done
done
ok "publish run succeeded"

# ── 4. crates.io ────────────────────────────────────────────────────────────

section "4. crates.io"
missing=("${crates[@]}")
for _ in $(seq 1 10); do
    still=()
    for crate in "${missing[@]}"; do
        num=$(curl -sS -A "$user_agent" "https://crates.io/api/v1/crates/$crate/$version" \
            | jq -r '.version.num // empty' 2> /dev/null || true)
        [ "$num" = "$version" ] || still+=("$crate")
    done
    missing=("${still[@]}")
    [ "${#missing[@]}" -eq 0 ] && break
    sleep 30
done
[ "${#missing[@]}" -eq 0 ] \
    || die "crates.io has no $version of: ${missing[*]} (the run succeeded: see its Publish job)"
ok "all ${#crates[@]} crates are on crates.io at $version"

# ── 5. GitHub release ───────────────────────────────────────────────────────

section "5. GitHub release"
if gh release view "$tag" --repo "$repo" > /dev/null 2>&1; then
    skip "the release exists: https://github.com/$repo/releases/tag/$tag"
else
    gh release create "$tag" --repo "$repo" --verify-tag --title "$title" --notes-file "$notes"
    ok "released"
fi

# ── 6. release branch ───────────────────────────────────────────────────────

section "6. release branch"
mapfile -t branches < <(
    {
        git for-each-ref --format='%(refname:short)' --points-at "$commit" refs/heads
        git for-each-ref --format='%(refname:lstrip=3)' --points-at "$commit" refs/remotes/origin
    } | grep -v -x -E 'main|HEAD' | sort -u
)
if [ "${#branches[@]}" -eq 0 ]; then
    skip "no branch other than main points at ${commit:0:9}"
fi
for branch in "${branches[@]}"; do
    open_prs=$(gh pr list --repo "$repo" --head "$branch" --state open --json number -q '[.[].number] | join(" ")')
    if [ -n "$open_prs" ]; then
        warn "$branch kept: pull request $open_prs is still open (close or merge it, then delete the branch)"
        continue
    fi
    if git rev-parse -q --verify "refs/heads/$branch" > /dev/null; then
        if git branch -d "$branch" > /dev/null 2>&1; then
            ok "deleted the local $branch"
        else
            warn "the local $branch kept: 'git branch -d $branch' refused (checked out in a worktree?)"
        fi
    fi
    if [ -n "$(git ls-remote --heads origin "refs/heads/$branch")" ]; then
        git push --quiet origin --delete "refs/heads/$branch"
        ok "deleted $branch on origin"
    fi
done

# ── 7. docs.rs ──────────────────────────────────────────────────────────────

section "7. docs.rs"
deadline=$(( $(date +%s) + docsrs_wait_min * 60 ))
pending=("${crates[@]}")
while :; do
    still=()
    for crate in "${pending[@]}"; do
        built=$(curl -sS -A "$user_agent" "https://docs.rs/crate/$crate/$version/status.json" \
            | jq -r '.doc_status // false' 2> /dev/null || echo false)
        if [ "$built" = "true" ]; then
            ok "docs.rs built $crate $version"
        else
            still+=("$crate")
        fi
    done
    pending=("${still[@]}")
    [ "${#pending[@]}" -eq 0 ] && break
    if [ "$(date +%s)" -ge "$deadline" ]; then
        for crate in "${pending[@]}"; do
            warn "docs.rs has not built $crate $version: https://docs.rs/crate/$crate/$version/builds (still queued, or failed)"
        done
        die "docs.rs did not build every crate within $docsrs_wait_min minutes; the release itself is done. Run the script again later to recheck"
    fi
    sleep 60
done

printf '\nnative-theme %s is released: https://github.com/%s/releases/tag/%s\n' "$version" "$repo" "$tag"
