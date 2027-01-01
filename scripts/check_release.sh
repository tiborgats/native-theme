#!/bin/bash

# Pre-release check script for native-theme workspace.
# Performs comprehensive checks before releasing a new version.
#
# Output design (glance-first):
#   * Each check renders a single-line status when done:
#         ✅ description    (2.3s)       — pass
#         ⚠  description    (9.2s) soft  — a warning (the run goes on; the
#                                          checks that warn are listed below)
#         ❌ description    (0.5s)       — hard failure (exits; with
#                                          --keep-going the run goes on)
#   * A warning, never a failure: the outdated dependencies (or a `cargo
#     outdated` that failed), TODO/FIXME comments, a step that passes with
#     warnings, a tag the version already has, a cross-target check whose
#     target or linker is missing (skipped), the showcases in CI's runner
#     environment where its packages can be neither fetched nor found, the
#     offline audit of --commit and --quick, the asset and compatibility
#     stamps while the CHANGELOG entry for the version is undated (and asset
#     sources with uncommitted changes), a tree outside git (the clean-tree
#     and release-tag checks skipped) and a step-cache record that could not
#     be written or removed. Every other check is hard.
#   * Each command's stdout/stderr is captured, not streamed, and printed in
#     full only when its check fails: streamed output would interleave with
#     the status lines and bury the summary.
#   * Sections are separated by `── Section ──` dividers.
#   * A final summary banner reports total / pass / warn / fail / elapsed,
#     and reprints every warning and every failure that did not exit, so
#     nothing is buried above.
#
# Requires jq: the crate list, the panic scan's directories and the per-crate
# sections are read from `cargo metadata`. The script installs nothing: a
# missing cargo-audit or cargo-outdated fails the full run with its install
# command, and a cross-target check whose target or linker is missing is
# skipped with a warning the summary repeats.
#
# Modes:
#   --beside-ci    the steps CI does not run, and no other: started on a pushed
#                  commit together with CI, before a release, so that nothing
#                  CI passes is run here again. CI's own steps are counted in
#                  the summary, not run. scripts/check_ci_split.py decides
#                  which those are, from ci.yml itself and scripts/ci_split.toml
#                  (its docstring says how); a step that is in neither ends the
#                  run before its first step, and so do tracked changes and a
#                  commit no branch of origin holds, which CI has not seen. A
#                  run that passes writes its commit's id to
#                  target/check-release-beside-ci, and
#                  scripts/publish_release.sh releases no other commit. It
#                  adds the steps only it has:
#                  the connectors' and the showcases' tests on this host, as
#                  on CI's runner those that need a GPU adapter, a desktop's
#                  icon themes or its fonts skip themselves or check less.
#   (no argument)  the full run: every section below, for a tree CI cannot
#                  run on. No rule asks for it: CI and --beside-ci together
#                  are the release's check.
#   --commit       the per-commit subset: skips the release-only checks
#                  (the release-tag check, the gpui connector's tests on GPUI
#                  Fast, native-theme's ignored stem-index test, docs.rs
#                  emulation, packaging, outdated
#                  dependencies, and the visual-asset and compatibility stamp
#                  checks), each printing "skipped (--commit mode)", and names
#                  them in the final summary. CI's MSRV checks (ci.yml's
#                  msrv job, on its three toolchains) run in it, and in
#                  --quick. The security audit runs in it
#                  too, and offline falls back to the cached advisory
#                  database with a warning (the section says how). Run every
#                  third code task (unit), counted from the last --commit, on
#                  a release's last code task, after a lock or toolchain
#                  change and where a plan names a task structural.
#   --quick        the per-task gate: --commit's steps but the release check
#                  (cargo check --release), and a test, docs or
#                  rust-version MSRV step is skipped where its key is
#                  unchanged since it last passed in --commit or --quick: its
#                  crates' reach and the files they include, the files
#                  outside the crates but those QUICK_UNREAD lists, the
#                  tools, the environment but its thread counts, its output,
#                  location and speed settings and the per-session variables
#                  of a terminal or session, the gate's scripts and its
#                  command. Its summary names the steps it left to --commit.
#                  Run at a task's end.
#   --list-steps   runs no step: prints every step of every mode, its
#                  description, a tab and its command, for
#                  scripts/check_ci_split.py. A step is one that asks
#                  step_wanted (run_check and run_tests do) before it runs.
#
# CI's MSRV job (every check it runs, each on its toolchain of three: the
# workspace's rust-version, the egui connectors' toolchain and
# native-theme-gpui's rust-version; -D warnings) runs in --commit and --quick
# (in --quick the two checks at the workspace's rust-version run only where
# anything their key follows changed: their crates' reach and included
# files, the files outside the crates but QUICK_UNREAD, the tools, the
# environment, their toolchain); the full run leaves them to --commit and CI.
#
# Speed in --commit and --quick, never in the full run (whose every step runs
# as it always has, through `cargo test`; it reads no record and records no
# pass, and a failure still removes the step's --quick record):
#   * cargo nextest, where installed, runs their test steps (cargo_tests,
#     below), each test in a process of its own and every binary's tests in
#     one pool; `cargo test --doc` keeps the doctests a step would run, and
#     the showcases' and connectors' tests in CI's runner environment stay
#     on cargo test.
#   * the step cache (scripts/step_cache.sh) skips a step whose declared
#     inputs (CACHE_INPUTS, below), tool versions, environment and command
#     are what they were when it last passed; the summary names each such
#     step "unchanged since <commit>". --quick's key is the step cache's too,
#     with its records in a set of their own. --no-cache runs every step:
#     it reads no record and records no pass; a failure still removes the
#     step's --quick record, so that no later --quick skips it.
#
# --keep-going: a hard failure of a step does not end the run: every step runs,
# each failure is printed where it happens and again in the summary, and the
# script exits 1 where any step failed. A failed step's dependants still run
# and may fail for its cause. The preflight's own failures (no Cargo.toml, no
# jq, no cargo metadata, no Python 3.11, a step the gate itself names wrongly,
# a tree or a commit --beside-ci refuses)
# still end the run at once. Without it the first hard failure ends the run,
# as the release needs.
#
# Formatting: `cargo fmt --all` formats the tree in place rather than checking
# it, by design: the per-commit gate formats what is about to be committed,
# and CI's `cargo fmt --all --check` refuses what was committed unformatted.

set -e  # Exit immediately if a command exits with a non-zero status
set -u  # Exit if an undefined variable is used

usage() {
    cat <<'EOF'
Usage: scripts/check_release.sh [--beside-ci | --commit | --quick] [--no-cache] [--keep-going]
       scripts/check_release.sh --list-steps

  --beside-ci    only the steps CI does not run (scripts/check_ci_split.py
                 and scripts/ci_split.toml say which); started beside CI on
                 the pushed commit before a release, it and CI are the
                 release's whole check; refuses tracked changes and a commit
                 that is on no branch of origin, and records the commit it
                 passed on for publish_release.sh
  (no argument)  every step, CI's among them; where CI runs on the commit,
                 --beside-ci does the rest
  --commit       the per-commit subset: every lint, check, test, docs,
                 widget-coverage, showcase-parity and archive-index gate,
                 CI's MSRV checks (on the msrv job's three toolchains)
                 and the security audit (offline: the cached
                 advisory database, a warning); skips the release-tag check,
                 the gpui connector's tests on GPUI Fast, native-theme's
                 ignored stem-index test, docs.rs emulation, packaging,
                 outdated dependencies, and the visual-asset
                 and compatibility stamp checks; run every third code
                 task (unit), counted from the last --commit, on a release's
                 last code task, after a lock or toolchain change and where
                 a plan names a task structural
  --quick        the per-task gate: --commit's steps but the release check
                 (cargo check --release), and a test, docs or
                 rust-version MSRV step is skipped where its crates, what
                 they build against and include, the other files outside
                 the crates but those QUICK_UNREAD lists (step_cache.sh),
                 the tools, the environment and its command are unchanged
                 since it last passed in --commit or --quick; the summary
                 names what it left to --commit; run at a task's end
  --no-cache     with --commit or --quick: run every step; reads no record
                 and records no pass; a failure still removes the step's
                 --quick record (the full run does the same)
  --keep-going   in any mode: a failed step does not end the run; every
                 step runs, the summary lists every failure, and the exit
                 code is 1 where any step failed (without it the first
                 hard failure ends the run)
  --list-steps   run nothing; print every step and its command
  -h, --help     print this help and exit

With --commit or --quick, cargo nextest runs the test steps where it is
installed (cargo test --doc the doctests; the runner-environment tests stay
on cargo test), and a compile-only or documentation step whose
declared inputs, tools, environment and command are unchanged since it last
passed is skipped, named in the summary
"unchanged since <commit>". The full run runs every step through cargo test;
it reads no record and records no pass; a failure still removes the step's
--quick record.
EOF
}

BESIDE_CI=""
LIST_STEPS=""
COMMIT_MODE=""
QUICK_MODE=""
NO_CACHE=""
KEEP_GOING=""
for arg in "$@"; do
    case "$arg" in
        --beside-ci) BESIDE_CI=1 ;;
        --list-steps) LIST_STEPS=1 ;;
        --commit) COMMIT_MODE=1 ;;
        --quick) QUICK_MODE=1 ;;
        --no-cache) NO_CACHE=1 ;;
        --keep-going) KEEP_GOING=1 ;;
        -h|--help) usage; exit 0 ;;
        *) printf "Unknown argument: %s\n\n" "$arg" >&2; usage >&2; exit 2 ;;
    esac
done

modes="$BESIDE_CI$LIST_STEPS$COMMIT_MODE$QUICK_MODE"
if [ "${#modes}" -gt 1 ]; then
    printf -- "--beside-ci, --commit, --quick and --list-steps exclude each other\n\n" >&2
    usage >&2
    exit 2
fi
if [[ $NO_CACHE && ! $COMMIT_MODE && ! $QUICK_MODE ]]; then
    printf -- "--no-cache goes with --commit or --quick\n\n" >&2
    usage >&2
    exit 2
fi
# --quick runs --commit's steps but the release check: every per-commit skip
# below holds for it, at its condition (COMMIT_MODE). MODE_FLAG names the mode
# in the texts.
MODE_FLAG=""
if [[ $QUICK_MODE ]]; then
    COMMIT_MODE=1
    MODE_FLAG="--quick"
elif [[ $COMMIT_MODE ]]; then
    MODE_FLAG="--commit"
fi

cd "$(dirname "$0")/.."  # every path below is relative to the repository root

source scripts/msrv_checks.sh

# --list-steps prints its lines alone: whatever else the script would say is
# dropped, step_wanted writes to descriptor 3, and a preflight that stops the
# listing says why on stderr (print_fail).
if [[ $LIST_STEPS ]]; then
    exec 3>&1 1>/dev/null
fi

# ─────────────────────────────────────────────────────────────────────────────
# Colour + icon vocabulary
# ─────────────────────────────────────────────────────────────────────────────
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
DIM='\033[2m'
BOLD='\033[1m'
NC='\033[0m' # No Color

ICON_OK='✅'
ICON_WARN='⚠️ '
ICON_FAIL='❌'
ICON_INFO='ℹ️ '
ICON_ROCKET='🚀'
ICON_PARTY='🎉'

# ─────────────────────────────────────────────────────────────────────────────
# Counters + warning and failure logs (re-printed in the final summary)
# ─────────────────────────────────────────────────────────────────────────────
PASS_COUNT=0
WARN_COUNT=0
FAIL_COUNT=0
WARNINGS=()
FAILURES=()
SKIPPED=()
CI_STEPS=()
SCRIPT_START=$SECONDS

# ─────────────────────────────────────────────────────────────────────────────
# Output primitives
# ─────────────────────────────────────────────────────────────────────────────
print_section() {
    # Compact section divider; with --beside-ci printed by the section's
    # first step that runs (step_wanted), as most have none.
    if [[ $BESIDE_CI ]]; then
        PENDING_SECTION="$1"
    else
        printf "\n${BOLD}${BLUE}── %s ──${NC}\n" "$1"
    fi
}
PENDING_SECTION=""

print_ok() {
    # $1 = description, $2 = optional elapsed (e.g. "2.3s")
    local elapsed="${2:-}"
    if [ -n "$elapsed" ]; then
        printf "${GREEN}${ICON_OK}${NC} %-48s ${DIM}%s${NC}\n" "$1" "$elapsed"
    else
        printf "${GREEN}${ICON_OK}${NC} %s\n" "$1"
    fi
    PASS_COUNT=$((PASS_COUNT + 1))
}

print_warn() {
    local elapsed="${2:-}"
    local suffix="${3:-}"  # e.g. "soft"
    if [ -n "$elapsed" ]; then
        printf "${YELLOW}${ICON_WARN}${NC} %-47s ${DIM}%s${NC} ${YELLOW}%s${NC}\n" "$1" "$elapsed" "$suffix"
    else
        printf "${YELLOW}${ICON_WARN}${NC} %s\n" "$1"
    fi
    WARNINGS+=("$1")
    WARN_COUNT=$((WARN_COUNT + 1))
}

print_fail() {
    local elapsed="${2:-}"
    if [[ $LIST_STEPS ]]; then
        printf "${RED}${ICON_FAIL}${NC} %s\n" "$1" >&2
    elif [ -n "$elapsed" ]; then
        printf "${RED}${ICON_FAIL}${NC} %-48s ${DIM}%s${NC}\n" "$1" "$elapsed"
    else
        printf "${RED}${ICON_FAIL}${NC} %s\n" "$1"
    fi
    FAILURES+=("$1")
    FAIL_COUNT=$((FAIL_COUNT + 1))
}

# After a step's failure (print_fail): the run ends, or with --keep-going it
# goes on to the next step; the summary lists every failure either way and
# the script then exits 1.
step_stop() {
    [[ $KEEP_GOING ]] || exit 1
}

print_info() {
    printf "${BLUE}${ICON_INFO}${NC} %s\n" "$1"
}

# The steps --beside-ci runs, by description: read from check_ci_split.py
# before the first step; and the steps this run has asked step_wanted for and
# makes.
declare -A LOCAL_STEPS=()
declare -A STEPS_MADE=()

# The commit CI runs on, for --beside-ci: HEAD with no tracked change on it,
# held by a branch of origin. Prints its id, or why there is none (then 1).
pushed_commit() {
    local commit changes holders
    commit=$(git rev-parse --verify HEAD 2>&1) || { printf "%s" "$commit"; return 1; }
    changes=$(git status --porcelain --untracked-files=no 2>&1) || { printf "%s" "$changes"; return 1; }
    if [ -n "$changes" ]; then
        printf "the tree has tracked changes, which CI does not check: commit and push them first"
        return 1
    fi
    holders=$(git for-each-ref --contains "$commit" refs/remotes/origin 2>&1) || { printf "%s" "$holders"; return 1; }
    if [ -z "$holders" ]; then
        printf "no branch of origin holds %s, so CI does not run on it: push it first" "${commit:0:9}"
        return 1
    fi
    printf "%s" "$commit"
}
# The id of the commit --beside-ci last passed on; scripts/publish_release.sh
# reads it.
BESIDE_CI_RECORD="target/check-release-beside-ci"

# Whether this run makes the step $1, without a word about it.
step_planned() {
    [[ ! $LIST_STEPS ]] && [[ ! $BESIDE_CI || -n "${LOCAL_STEPS[$1]+set}" ]]
}

# Every step asks this first ($1 its description, $2... its command): returns
# 0 where the run makes it. --list-steps prints it and makes none; --beside-ci
# leaves those to CI that check_ci_split.py did not name.
step_wanted() {
    if [[ $LIST_STEPS ]]; then
        printf "%s\t" "$1" >&3
        shift
        [ "$#" -eq 0 ] || printf "%q " "$@" >&3
        printf "\n" >&3
        return 1
    fi
    if ! step_planned "$1"; then
        CI_STEPS+=("$1")
        return 1
    fi
    STEPS_MADE["$1"]=1
    if [ -n "$PENDING_SECTION" ]; then
        printf "\n${BOLD}${BLUE}── %s ──${NC}\n" "$PENDING_SECTION"
        PENDING_SECTION=""
    fi
}

print_skipped() {
    # $1 = section name, re-printed in the final summary
    printf "${DIM}   skipped (%s mode)${NC}\n" "$MODE_FLAG"
    SKIPPED+=("$1")
}

# The steps the step cache skipped, each "unchanged since <commit>".
print_cached() {
    if [ "${#CACHED[@]}" -gt 0 ]; then
        printf "\n${BOLD}Skipped, unchanged since their last pass (step cache; --no-cache runs them):${NC}\n"
        for c in "${CACHED[@]}"; do
            printf "   ${DIM}%s${NC}\n" "$c"
        done
    fi
}

# The steps --quick left to --commit, their --quick key unchanged since their
# last pass, each "unchanged since <commit>".
print_quick_unchanged() {
    if [ "${#QUICK_UNCHANGED[@]}" -gt 0 ]; then
        printf "\n${BOLD}Left to --commit, unchanged since their last pass (--quick):${NC}\n"
        for c in "${QUICK_UNCHANGED[@]}"; do
            printf "   ${DIM}%s${NC}\n" "$c"
        done
    fi
}

# Human-friendly elapsed time: "1m 23s" or "5s".
format_elapsed() {
    local secs="$1"
    if [ "$secs" -lt 60 ]; then
        printf "%ds" "$secs"
    else
        printf "%dm %02ds" "$((secs / 60))" "$((secs % 60))"
    fi
}

# ─────────────────────────────────────────────────────────────────────────────
# Check runners
#
# run_check       — hard fail (exits on command failure)
# run_tests       — run_check for `cargo test`: filters the noise from its
#                   output and fails when the run passes no test (a filter or
#                   a cfg that matches nothing exits 0 with "0 passed")
# run_tests_min N — run_tests with N as the minimum of passed tests
# ─────────────────────────────────────────────────────────────────────────────

# Filter pattern for cargo test: drop individual "test NAME ... ok" lines while
# keeping FAILED, ignored, compile warnings/errors, the "running N tests"
# header, and the "test result:" per-binary summary.
TEST_OK_FILTER='^test .+ \.\.\. ok$'

# Stricter noise filter for `cargo test`: keeps only the pieces that matter —
# the "running N tests" header, the per-binary "test result: ..." summary,
# any FAILED lines, and any ignored-test markers. Suppresses blank lines,
# "Running unittests .../..." paths, "Doc-tests" headers, and "merged doctests
# compilation took ..." footers.
TEST_NOISE_FILTER='^test .+ \.\.\. ok$|^\s*$|^\s*Running (unittests|tests|benches)|^\s*Finished |^\s*Compiling |^\s+Doc-tests |^all doctests ran |^   Doc-tests |^\s*Generated |test .+ \.\.\. ignored$'

run_check() {
    # $1 = description, $2... = command
    step_wanted "$@" || return 0
    local description="$1"
    shift
    local cache_key=""
    step_cached "$description" cache_key check "$@" && return 0
    local start=$SECONDS
    local output
    local status=0
    set +e
    output=$("$@" 2>&1)
    status=$?
    set -e
    local elapsed
    elapsed=$(format_elapsed "$((SECONDS - start))")

    if [ "$status" -eq 0 ]; then
        # A check that passes may still warn (a `cargo check` that compiles
        # with warnings): the step is then one warning, its `warning:` lines
        # shown under it and listed in the summary, not dropped with the rest.
        local warnings
        warnings=$(grep '^warning:' <<<"$output" || true)
        if [ -n "$warnings" ]; then
            print_warn "$description" "$elapsed" "passed, with warnings"
            local warning
            while IFS= read -r warning; do
                printf "   %s\n" "$warning"
                WARNINGS+=("$description: $warning")
            done <<<"$warnings"
        else
            print_ok "$description" "$elapsed"
        fi
        step_passed "$description" "$cache_key" "$@"
    else
        step_failed "$description"
        # Failure: dump full output so the user sees what broke.
        printf "%s\n" "$output" >&2
        print_fail "$description" "$elapsed"
        printf "${RED}   Failed command:${NC} %s\n" "$*" >&2
        step_stop
    fi
}

_run_tests_impl() {
    # $1 = description, $2 = minimum passed, $3... = command
    local description="$1"
    local min_passed="$2"
    shift 2
    step_wanted "$description" "$@" || return 0
    local cache_key=""
    step_cached "$description" cache_key test "$@" && return 0
    local start=$SECONDS
    local output
    local status=0
    set +e
    output=$("$@" 2>&1)
    status=$?
    set -e
    local elapsed
    elapsed=$(format_elapsed "$((SECONDS - start))")

    # cargo test's "test result: ok. N passed" per binary and nextest's
    # "N tests run: N passed" summary (cargo_tests runs both where nextest is
    # used: nextest the tests, cargo test --doc the doctests).
    local total_passed=0
    if [ "$status" -eq 0 ]; then
        total_passed=$(printf "%s\n" "$output" \
            | grep -oE 'test result: ok\. [0-9]+ passed|[0-9]+ tests? run: [0-9]+ passed' \
            | awk '{sum += $(NF - 1)} END {print sum+0}')
    fi

    if [ "$status" -eq 0 ] && [ "$total_passed" -ge "$min_passed" ]; then
        # Successful run: print compact summary (sum passed across binaries).
        # nextest counts an ignored test as skipped.
        local total_ignored total_skipped
        total_ignored=$(printf "%s\n" "$output" \
            | grep -oE '[0-9]+ ignored' \
            | awk '{sum += $1} END {print sum+0}')
        total_skipped=$(printf "%s\n" "$output" \
            | grep -oE 'tests? run: [0-9]+ passed.*' | grep -oE '[0-9]+ skipped' \
            | awk '{sum += $1} END {print sum+0}')
        local detail=""
        if [ "$total_passed" -gt 0 ] || [ "$total_ignored" -gt 0 ] || [ "$total_skipped" -gt 0 ]; then
            detail=" ${total_passed} passed"
            if [ "$total_ignored" -gt 0 ]; then
                detail="${detail}, ${total_ignored} ignored"
            fi
            if [ "$total_skipped" -gt 0 ]; then
                detail="${detail}, ${total_skipped} skipped"
            fi
        fi
        if [ -n "$detail" ]; then
            printf "${GREEN}${ICON_OK}${NC} %-36s ${DIM}%-9s${NC} ${DIM}%s${NC}\n" \
                "$description" "$elapsed" "·$detail"
        else
            print_ok "$description" "$elapsed"
            step_passed "$description" "$cache_key" "$@"
            return
        fi
        PASS_COUNT=$((PASS_COUNT + 1))
        step_passed "$description" "$cache_key" "$@"
    else
        step_failed "$description"
        # Failure: dump filtered output so the user sees what broke.
        printf "%s\n" "$output" | grep -v -E "$TEST_NOISE_FILTER" >&2 || true
        if [ "$status" -eq 0 ]; then
            printf "${RED}   %s passed, fewer than the minimum of %s:${NC} a filter or cfg that matches nothing still exits 0\n" \
                "$total_passed" "$min_passed" >&2
        fi
        print_fail "$description" "$elapsed"
        printf "${RED}   Failed command:${NC} %s\n" "$*" >&2
        step_stop
    fi
}

run_tests()      { _run_tests_impl "$1" 1 "${@:2}"; }
run_tests_min()  { _run_tests_impl "$2" "$1" "${@:3}"; }

# `cargo test <args>` as a test step runs it. In --commit and --quick where
# cargo-nextest is installed (HAVE_NEXTEST), `cargo nextest run <args>`
# instead, then `cargo test <args> --doc` where `cargo test <args>` would run
# doctests (no target selected, a package with a doctested library), so the
# step runs the tests it ran before. `--no-tests=pass` leaves a run of no test
# to run_tests' minimum, as with `cargo test`; `--status-level fail` lists the
# failures alone, the summary line is run_tests' count, and `--color never`
# keeps colour codes out of it whatever the terminal. RUST_TEST_THREADS caps
# nextest's test processes as it caps cargo test's threads, unless
# NEXTEST_TEST_THREADS, nextest's own variable, is set. Arguments for the
# test binaries (after a `--`) fail the step: no step passes any, and
# nextest takes libtest's forms differently (it ignores `--skip`).
cargo_tests() {
    if [[ ! $HAVE_NEXTEST ]]; then
        cargo test "$@"
        return
    fi
    local arg
    for arg in "$@"; do
        if [ "$arg" = "--" ]; then
            printf "cargo_tests: no nextest form for test-binary arguments: %s\n" "$*" >&2
            return 1
        fi
    done
    local threads=()
    if [ -n "${RUST_TEST_THREADS:-}" ] && [ -z "${NEXTEST_TEST_THREADS:-}" ]; then
        threads=(--test-threads "$RUST_TEST_THREADS")
    fi
    cargo nextest run --no-tests=pass --status-level fail --final-status-level fail \
        --color never ${threads[@]+"${threads[@]}"} "$@" || return
    if doctests_selected "$@"; then
        cargo test "$@" --doc
    fi
}

# Whether `cargo test <args>` runs doctests: no target selected, and the
# package `-p` names has a library target with doctests.
doctests_selected() {
    local arg package=""
    local previous=""
    for arg in "$@"; do
        case "$arg" in
            --lib | --bins | --bin | --bin=* | --tests | --test | --test=* | --examples | --example | \
                --example=* | --benches | --bench | --bench=* | --all-targets | --doc) return 1 ;;
        esac
        if [ "$previous" = "-p" ]; then
            package="$arg"
        fi
        previous="$arg"
    done
    [ -n "$package" ] || return 1
    jq -e --arg name "$package" \
        'any(.packages[] | select(.name == $name) | .targets[]; .doctest and any(.kind[]; . == "lib" or . == "proc-macro"))' \
        <<<"$WORKSPACE_METADATA" >/dev/null
}

# A step the cache skips ($1 its description, $2 the name of the caller's
# variable for its key, $3 "test" for a test step or "check", $4... its
# command): returns 0, the step printed as unchanged, where it last passed
# with the key its run has now; else 1, the key in $2 ("<set> <kind> <key>"),
# empty where no key is computed. The strict key decides for a step whose
# inputs CACHE_INPUTS declares, where the strict set is on and its reach is
# accepted. A test or docs step it does not decide, and a check at the
# workspace's rust-version, take the --quick key (quick_key_kind), which --quick
# looks up and both modes record. No key where a cache or a set is off, or
# a step's inputs cannot be resolved (a refused reach, whose reason is
# printed once) or hashed. Each of those is tested as a condition, so a key
# that cannot be computed runs the step.
step_cached() {
    local step_description="$1"
    local key_variable="$2"
    local step_kind="$3"
    shift 3
    printf -v "$key_variable" "%s" ""
    [[ $STEP_CACHE ]] || return 1
    local step_inputs=() step_key step_label
    if [[ $STEP_CACHE_STRICT && -n "${CACHE_INPUTS[$step_description]+set}" ]]; then
        if ! cache_inputs "$step_description" step_inputs; then
            print_cache_notes
        elif step_key=$(step_cache_key "$step_description" "${step_inputs[@]}" -- "$@"); then
            if step_label=$(step_cache_hit "$step_description" "$step_key"); then
                printf "${DIM}↷  %-47s unchanged since %s${NC}\n" "$step_description" "$step_label"
                CACHED+=("$step_description: unchanged since $step_label")
                return 0
            fi
            printf -v "$key_variable" "strict - %s" "$step_key"
            return 1
        fi
    fi
    local quick_kind crates step_base
    if ! quick_kind=$(quick_key_kind "$step_kind" "$@"); then
        return 1
    fi
    if [ "$quick_kind" != msrv ] && ! command_names_package "$@"; then
        print_fail "a test or docs step names no crate with -p: $step_description"
        exit 1
    fi
    [[ $STEP_CACHE_QUICK ]] || return 1
    if ! crates=$(step_cache_command_crates "$@"); then
        return 1
    fi
    if ! step_cache_quick_inputs "$crates" step_inputs; then
        print_cache_notes
        return 1
    fi
    if ! step_base=$(quick_step_base "$quick_kind" "$STEP_CACHE_QUICK_BASE"); then
        return 1
    fi
    if ! step_key=$(STEP_CACHE_QUICK_BASE="$step_base"
        step_cache_key --quick "$step_description" "${step_inputs[@]}" -- "$@"); then
        return 1
    fi
    if [[ $QUICK_MODE ]] && step_label=$(step_cache_hit --quick "$step_description" "$step_key"); then
        printf "${DIM}↷  %-47s unchanged since %s (--quick)${NC}\n" "$step_description" "$step_label"
        QUICK_UNCHANGED+=("$step_description: unchanged since $step_label")
        return 0
    fi
    printf -v "$key_variable" "quick %s %s" "$quick_kind" "$step_key"
    return 1
}

# Records a step that passed ($1 its description, $2 its key from
# step_cached, $3... its command), where its inputs still have the key they
# had before it ran: the key computed again, for the --quick key with its
# base computed again too. A record that cannot be written is a warning.
step_passed() {
    local step_description="$1"
    local key_set key_kind step_key
    read -r key_set key_kind step_key <<<"$2"
    shift 2
    [ -n "$step_key" ] || return 0
    local step_inputs=() passed_key crates tools base step_base
    if [ "$key_set" = strict ]; then
        if ! cache_inputs "$step_description" step_inputs; then
            return 0
        fi
        if ! passed_key=$(step_cache_key "$step_description" "${step_inputs[@]}" -- "$@"); then
            return 0
        fi
        if [ "$passed_key" = "$step_key" ]; then
            step_cache_record "$step_description" "$step_key" \
                || print_warn "step cache: the pass of \"$step_description\" not recorded (its record could not be written)"
        fi
        return 0
    fi
    if ! crates=$(step_cache_command_crates "$@"); then
        return 0
    fi
    if ! step_cache_quick_inputs "$crates" step_inputs; then
        return 0
    fi
    if ! tools=$(cache_tool_versions); then
        return 0
    fi
    if ! base=$(step_cache_quick_base "$tools"); then
        return 0
    fi
    if ! step_base=$(quick_step_base "$key_kind" "$base"); then
        return 0
    fi
    if ! passed_key=$(STEP_CACHE_QUICK_BASE="$step_base"
        step_cache_key --quick "$step_description" "${step_inputs[@]}" -- "$@"); then
        return 0
    fi
    if [ "$passed_key" = "$step_key" ]; then
        step_cache_record --quick "$step_description" "$step_key" \
            || print_warn "step cache: the --quick pass of \"$step_description\" not recorded (its record could not be written)"
    fi
}

# A step that failed ($1 its description): its --quick record removed, so
# that no later --quick skips it on a key recorded before the failure,
# whichever key the failing run had, in every mode (the full run and
# --no-cache too: STEP_CACHE_DIR is set in all of them). A record that cannot
# be removed is a warning; nothing is printed otherwise.
step_failed() {
    step_cache_forget --quick "$1" \
        || print_warn "step cache: the --quick record of \"$1\" not removed after its failure (it could not be deleted)"
}

# The kind of --quick key a step takes ($1 "test" for a test step, $2... its
# command), printed: "test"; "msrv" for a check msrv_check marks as keyed
# (MSRV_QUICK_TOOLCHAIN set while it runs: the two at the workspace's
# rust-version; the other two toolchains' checks build in the shared build
# folder and keep running, as every compile-only step does); "docs" where
# the command's first `cargo` word is followed by `doc`. Returns 1 for any
# other step.
quick_key_kind() {
    if [ "$1" = test ]; then
        printf "test"
        return 0
    fi
    if [ -n "${MSRV_QUICK_TOOLCHAIN-}" ]; then
        printf "msrv"
        return 0
    fi
    shift
    local i
    local command=("$@")
    for ((i = 0; i < ${#command[@]}; i++)); do
        if [ "${command[$i]}" = cargo ]; then
            if [ "${command[$((i + 1))]-}" = doc ]; then
                printf "docs"
                return 0
            fi
            return 1
        fi
    done
    return 1
}

# Whether the command $@ names a crate with -p (or --package) before any `--`.
command_names_package() {
    local argument
    for argument in "$@"; do
        case "$argument" in
            --) return 1 ;;
            -p | --package | --package=*) return 0 ;;
        esac
    done
    return 1
}

# The base of a --quick key of the kind $1, from the --quick base $2: that
# base, and for a check at the workspace's rust-version a hash of it and
# `rustc $MSRV_QUICK_TOOLCHAIN -vV`, the toolchain the check runs
# (msrv_checks has found it installed before its step starts). Returns 1
# where no toolchain is set or rustc fails.
quick_step_base() {
    local -
    set -o pipefail
    if [ "$1" != msrv ]; then
        printf "%s" "$2"
        return 0
    fi
    local toolchain_version step_base
    [ -n "${MSRV_QUICK_TOOLCHAIN-}" ] || return 1
    if ! toolchain_version=$(rustc "$MSRV_QUICK_TOOLCHAIN" -vV 2>&1); then
        return 1
    fi
    if ! step_base=$(printf 'base %s\ntoolchain\n%s\n' "$2" "$toolchain_version" | sha256sum | cut -d' ' -f1); then
        return 1
    fi
    printf "%s" "$step_base"
}

# The step cache's notes (a reach refused, and why), each once.
print_cache_notes() {
    local note
    for note in ${STEP_CACHE_NOTES[@]+"${STEP_CACHE_NOTES[@]}"}; do
        print_info "step cache: $note"
    done
    STEP_CACHE_NOTES=()
}

# A cargo subcommand the full run needs. A missing one fails with its install
# command and its section does not run; it is never installed (a check
# installs nothing, and a prompt would end a run that has no terminal).
# $1 = tool, $2 = the section that needs it. Returns 1 when it is missing.
check_tool() {
    local tool_name="$1"
    local subcommand="${tool_name#cargo-}"

    if cargo "$subcommand" --help >/dev/null 2>&1; then
        print_ok "$tool_name installed"
        return 0
    fi
    print_fail "$tool_name not installed: $2 not run (cargo install $tool_name)"
    return 1
}

# ─────────────────────────────────────────────────────────────────────────────
# Preflight
# ─────────────────────────────────────────────────────────────────────────────
if [ ! -f "Cargo.toml" ]; then
    print_fail "Cargo.toml not found — run from project root"
    exit 1
fi

if ! command -v jq &>/dev/null; then
    print_fail "jq not found: the crate list is read from cargo metadata with jq; install jq and rerun"
    exit 1
fi

# The workspace members, read once: the panic scan's directories, the
# per-crate loops and the examples come from it. An empty
# list would skip every per-crate loop and still end green.
if ! WORKSPACE_METADATA=$(cargo metadata --no-deps --format-version 1); then
    print_fail "cargo metadata failed (its error is above)"
    exit 1
fi
WORKSPACE_CRATES=$(jq -r '.packages[].name' <<<"$WORKSPACE_METADATA")
if [ -z "$WORKSPACE_CRATES" ]; then
    print_fail "cargo metadata lists no workspace crate"
    exit 1
fi

CURRENT_VERSION=$(grep -E '^version\s*=' Cargo.toml | sed -E 's/.*"([^"]+)".*/\1/')

if [[ $BESIDE_CI ]]; then
    printf "\n${BOLD}${ICON_ROCKET} native-theme v%s · the checks CI does not run (--beside-ci)${NC}\n" "$CURRENT_VERSION"
    if ! BESIDE_CI_COMMIT=$(pushed_commit); then
        print_fail "--beside-ci checks the commit CI runs on: $BESIDE_CI_COMMIT"
        exit 1
    fi
    rm -f "$BESIDE_CI_RECORD"
    if ! LOCAL_STEP_NAMES=$(python3 -I scripts/check_ci_split.py --local-steps); then
        print_fail "the steps CI runs are not known (scripts/check_ci_split.py, above)"
        exit 1
    fi
    while IFS= read -r step; do
        LOCAL_STEPS["$step"]=1
    done <<<"$LOCAL_STEP_NAMES"
elif [[ $QUICK_MODE ]]; then
    printf "\n${BOLD}${ICON_ROCKET} native-theme v%s · per-task checks (--quick)${NC}\n" "$CURRENT_VERSION"
elif [[ $COMMIT_MODE ]]; then
    printf "\n${BOLD}${ICON_ROCKET} native-theme v%s · per-commit checks (--commit)${NC}\n" "$CURRENT_VERSION"
else
    printf "\n${BOLD}${ICON_ROCKET} native-theme v%s · pre-release checks${NC}\n" "$CURRENT_VERSION"
fi

# ─────────────────────────────────────────────────────────────────────────────
# Speed in --commit and --quick: cargo nextest and the step cache (the header
# says what each does). The full run sets neither: HAVE_NEXTEST and
# STEP_CACHE stay empty there, so cargo_tests is `cargo test` and step_cached
# skips nothing, whatever the environment.
# ─────────────────────────────────────────────────────────────────────────────
HAVE_NEXTEST=""
STEP_CACHE=""
CACHED=()
QUICK_UNCHANGED=()
if [[ $COMMIT_MODE ]]; then
    if cargo nextest --version >/dev/null 2>&1; then
        HAVE_NEXTEST=1
    fi
    if [[ ! $NO_CACHE ]]; then
        STEP_CACHE=1
    fi
fi

# The step cache's inputs, by step description (scripts/step_cache.sh). A
# step with no entry always runs; an entry names every file, directory and
# glob the step's command reads, `@rust:<crates>` standing for what a cargo
# step on those crates reads (cache_inputs, in step_cache.sh). Only steps
# whose reads are known are listed:
#   * a cargo step on the host that compiles and runs nothing (check,
#     clippy, the strict panic lints, rustdoc) reads what rustc and the build
#     scripts read, as cache_inputs lists it; the strict panic lints read
#     their script too. The cross-target steps are not listed: the reach is
#     the host's, and a target's own dependencies may build C code. Neither
#     are the feature combinations (one step over every crate, whose reach
#     holds the connectors' host probes) and the examples, which link;
#   * no test step is cached: a test step also reads what its tests read,
#     native-theme's the desktop they run on, native-theme-build's a
#     `cargo check` of a fresh project against crates.io, showcase-support's
#     scripts/ at run time and the connectors' the desktop and
#     `cargo metadata` (the --quick key decides for them in --quick,
#     step_cached);
#   * no Python check is cached: they read Cargo's registry, the connectors'
#     sources or every README, which were not traced for this.
# The reach of the gpui, iced and egui connectors holds the host probes cc
# and pkg-config, so their steps are refused and run every time.
# CACHE_HOST_PROBES are the registry build helpers that read the host's
# libraries or compilers; CACHE_TRUSTED_BUILD_CODE the workspace packages
# whose build script or procedural macro reads only its own directory
# (native-theme's build.rs its icons/);
# CACHE_REVIEWED_REGISTRY_CODE the registry packages with a build script or
# a procedural macro that the cached steps' reaches hold, each by name and
# version, each searched for the programs it runs, the files it reads and
# the variables it reads: rustc run for its version or features (keyed by
# `rustc -vV`), Cargo's variables, zerocopy reading its own pinned manifest,
# libm's ENSURE_NO_PANIC, libc's WIND_RELEASE_ID, LIBC_CI,
# LIBC_BUILD_VERBOSE, RUST_LIBC_UNSTABLE_* and RUSTC_WRAPPER (keyed with the
# environment), icu_normalizer_data's ICU4X_DATA_DIR (the variable keyed so,
# not the folder it would name), libc running `emcc -dumpversion` (a cfg of
# the Emscripten target's code alone) and `freebsd-version` under LIBC_CI,
# inotify-sys running pkg-config on NetBSD and OpenBSD only, and rustversion's
# macros reading the clock (for date comparisons a stable toolchain does not
# evaluate). A reach holding such a package the list does not name is
# refused, the package named: a Cargo.lock change that adds or moves one
# runs its steps until the change's review lists it. The list names crates.io
# packages alone: build code from any other source (a git fork, another
# registry, a [patch]) refuses the reach whatever the list says, the package
# named.
CACHE_HOST_PROBES="pkg-config cc cmake bindgen system-deps vcpkg metadeps"
CACHE_TRUSTED_BUILD_CODE="native-theme"
CACHE_REVIEWED_REGISTRY_CODE=(
    # Build scripts.
    "ahash v0.8.15" "async-io v2.7.0" "cpufeatures v0.3.2" "crc32fast v1.5.6"
    "crossbeam-utils v0.8.23" "getrandom v0.4.4" "icu_normalizer_data v2.4.0" "inotify-sys v0.1.8"
    "libc v0.2.192" "libm v0.2.16" "num-traits v0.2.19" "parking_lot_core v0.9.12" "proc-macro2 v1.0.113"
    "quote v1.0.47" "rustix v1.1.7" "rustversion v1.0.23" "serde_core v1.0.230"
    "serde_json v1.0.157" "serde v1.0.230" "slotmap v1.1.1" "thiserror v1.0.69"
    "thiserror v2.0.27" "unicode-general-category v1.1.0" "zerocopy v0.8.66" "zmij v1.0.23"
    # Procedural macros (rustversion, above, has both).
    "async-recursion v1.2.0" "async-trait v0.1.95" "bytemuck_derive v1.12.1" "darling_macro v0.23.0"
    "displaydoc v0.2.7" "enumflags2_derive v0.7.12" "futures-macro v0.3.34" "serde_derive v1.0.230" "serde_repr v0.1.21"
    "serde_with_macros v3.22.0" "thiserror-impl v1.0.69" "thiserror-impl v2.0.27"
    "tracing-attributes v0.1.32" "yoke-derive v0.8.4" "zbus_macros v5.19.1" "zerofrom-derive v0.1.8"
    "zerovec-derive v0.11.7" "zvariant_derive v5.15.1"
)
STRICT_PANIC_INPUTS="scripts/check_strict_panic.sh"
declare -A CACHE_INPUTS=(
    ["clippy (native-theme, Linux features)"]="@rust:native-theme"
    ["clippy (native-theme-gpui, native, watch)"]="@rust:native-theme-gpui"
    ["clippy (native-theme-gpui, gpui-fast, native, watch)"]="@rust:native-theme-gpui"
    ["clippy (native-theme-gpui, official GPUI alone)"]="@rust:native-theme-gpui"
    ["clippy (native-theme-gpui, default features but widgets)"]="@rust:native-theme-gpui"
    ["clippy (native-theme-iced, iced_aw, watch, native)"]="@rust:native-theme-iced"
    ["clippy (native-theme-iced, the showcase's required features)"]="@rust:native-theme-iced"
    ["clippy (native-theme-egui, all features)"]="@rust:native-theme-egui"
    ["clippy (native-theme-egui-widgets, all features)"]="@rust:native-theme-egui-widgets"
    ["strict-panic (native-theme, Linux features)"]="@rust:native-theme $STRICT_PANIC_INPUTS"
    ["strict-panic (native-theme, no features)"]="@rust:native-theme $STRICT_PANIC_INPUTS"
    ["strict-panic (native-theme-iced, iced_aw, watch, native)"]="@rust:native-theme-iced $STRICT_PANIC_INPUTS"
    ["strict-panic (showcase-iced, iced_aw, watch, native)"]="@rust:native-theme-iced $STRICT_PANIC_INPUTS"
    ["strict-panic (showcase-iced, default features, iced_aw)"]="@rust:native-theme-iced $STRICT_PANIC_INPUTS"
    ["strict-panic (native-theme-gpui, native, watch)"]="@rust:native-theme-gpui $STRICT_PANIC_INPUTS"
    ["strict-panic (native-theme-gpui, gpui-fast, native, watch)"]="@rust:native-theme-gpui $STRICT_PANIC_INPUTS"
    ["strict-panic (showcase-gpui, native, watch)"]="@rust:native-theme-gpui $STRICT_PANIC_INPUTS"
    ["strict-panic (showcase-gpui, gpui-fast, native, watch)"]="@rust:native-theme-gpui $STRICT_PANIC_INPUTS"
    ["strict-panic (showcase-egui, all features)"]="@rust:native-theme-egui $STRICT_PANIC_INPUTS"
    ["strict-panic (showcase-egui, no features)"]="@rust:native-theme-egui $STRICT_PANIC_INPUTS"
    ["docs (native-theme)"]="@rust:native-theme"
    ["docs, private items (native-theme, Linux features)"]="@rust:native-theme"
    ["docs (native-theme-iced, all features)"]="@rust:native-theme-iced"
    ["docs (native-theme-egui, all features)"]="@rust:native-theme-egui"
    ["docs (native-theme-egui-widgets, all features)"]="@rust:native-theme-egui-widgets"
)
for crate in $WORKSPACE_CRATES; do
    CACHE_INPUTS["check ($crate)"]="@rust:$crate"
    CACHE_INPUTS["clippy ($crate)"]="@rust:$crate"
    CACHE_INPUTS["strict-panic ($crate)"]="@rust:$crate $STRICT_PANIC_INPUTS"
    CACHE_INPUTS["docs, private items ($crate)"]="@rust:$crate"
done
# The release check reads every workspace crate; on GPUI Fast the gpui
# connector, with iced_aw the iced connector.
CACHE_INPUTS["release check (workspace, examples)"]="@rust:$(paste -sd, <<<"$WORKSPACE_CRATES")"
CACHE_INPUTS["release check (native-theme-gpui, gpui-fast, examples)"]="@rust:native-theme-gpui"
CACHE_INPUTS["release check (native-theme-iced, iced_aw, examples)"]="@rust:native-theme-iced"

# The tool versions every key's base holds. Returns 1 where a tool's version
# cannot be read: no key may hold its error in place of its version.
cache_tool_versions() {
    local nextest_version=""
    if [[ $HAVE_NEXTEST ]]; then
        nextest_version=$(cargo nextest --version 2>&1) || return 1
    fi
    rustc -vV 2>&1 || return 1
    cargo -vV 2>&1 || return 1
    cargo clippy -V 2>&1 || return 1
    rustdoc -V 2>&1 || return 1
    rustfmt -V 2>&1 || return 1
    python3 -VV 2>&1 || return 1
    printf "nextest %s\n" "$nextest_version"
}

# Every key's base: the tool versions $1 (cache_tool_versions), the gate's
# five scripts (the include helper loads its lexer from
# check_panic_patterns.py; this script sources msrv_checks.sh) and the
# environment (step_cache_environment). Returns 1 where a script cannot be
# read or the environment hashed.
cache_base() {
    printf "%s\n" "$1"
    sha256sum scripts/check_release.sh scripts/step_cache.sh scripts/step_cache_includes.py \
        scripts/check_panic_patterns.py scripts/msrv_checks.sh || return 1
    step_cache_environment || return 1
}

# The step cache's two sets: the strict one (step_cache_init, the full
# metadata) and the --quick one (step_cache_init_quick), each on or off for
# the run on its own, each saying why where it is off. A step the strict set
# would key runs while it is off; a test or docs step it declares then takes
# the --quick key (step_cached). With the --quick set off, no --quick key is
# looked up or recorded: --quick runs every step it would key. A tool whose
# version cannot be read turns both off. The functions are loaded, and the
# folder set, in every mode (loading runs nothing): a failing step loses its
# --quick record whatever the mode (step_failed).
# shellcheck source=scripts/step_cache.sh
source scripts/step_cache.sh
STEP_CACHE_DIR="target/check-release-cache"
if [[ $STEP_CACHE ]]; then
    STEP_CACHE_QUICK_LOOKUP="$QUICK_MODE"
    cache_label=$(git rev-parse --short HEAD 2>/dev/null || printf "an unknown commit")
    if [ -n "$(git status --porcelain 2>/dev/null)" ]; then
        cache_label="$cache_label with uncommitted changes"
    fi
    cache_tools_error=""
    if ! cache_tools=$(cache_tool_versions); then
        cache_tools=""
        cache_tools_error="a tool's version could not be read (cache_tool_versions)"
    fi
    cache_base_text=""
    if [[ ! $cache_tools_error ]]; then
        cache_base_text=$(cache_base "$cache_tools") || cache_base_text=""
    fi
    # Both sets are set up before either note is printed: in --quick, the
    # strict note says what the --quick set may still skip only where it is on.
    cache_strict_off=""
    if ! step_cache_init "$STEP_CACHE_DIR" "$cache_label" "$cache_base_text" \
        || ! step_cache_full_metadata; then
        cache_strict_off="${cache_tools_error:-$STEP_CACHE_OFF_REASON}"
    fi
    cache_quick_off=""
    if [[ $cache_tools_error ]]; then
        cache_quick_off="$cache_tools_error"
    elif ! quick_base=$(step_cache_quick_base "$cache_tools"); then
        cache_quick_off="its base could not be computed: $quick_base"
    elif ! step_cache_init_quick "$quick_base"; then
        cache_quick_off="$STEP_CACHE_QUICK_OFF_REASON"
    fi
    if [[ $cache_strict_off ]]; then
        if [[ $QUICK_MODE && $STEP_CACHE_QUICK ]]; then
            print_info "step cache: the strict keys off for this run, no strict key is computed (the --quick key may still skip a test or docs step or a rust-version MSRV check): $cache_strict_off"
        else
            print_info "step cache: the strict keys off for this run, every step they key runs: $cache_strict_off"
        fi
    fi
    if [[ $cache_quick_off ]]; then
        print_info "step cache: the --quick keys off for this run, none looked up or recorded: $cache_quick_off"
    fi
    if [[ $STEP_CACHE_STRICT || $STEP_CACHE_QUICK ]]; then
        print_info "step cache: on (target/check-release-cache; --no-cache runs every step)"
    else
        STEP_CACHE=""
    fi
fi
if [[ $HAVE_NEXTEST ]]; then
    print_info "test steps: cargo nextest (doctests: cargo test --doc)"
fi

# ─────────────────────────────────────────────────────────────────────────────
# Section: environment
# ─────────────────────────────────────────────────────────────────────────────
print_section "Environment"

# `git rev-parse`, not a `.git` directory: in a worktree `.git` is a file.
# `git status --porcelain` counts staged and untracked files too.
if ! step_wanted "clean tree and release tag"; then
    :
elif ! git rev-parse --is-inside-work-tree >/dev/null 2>&1; then
    print_warn "Not in a git work tree (the clean-tree and release-tag checks skipped)"
else
    if ! GIT_STATUS=$(git status --porcelain); then
        print_fail "git status failed (its error is above)"
    elif [ -n "$GIT_STATUS" ]; then
        print_info "Uncommitted changes present ($(printf "%s\n" "$GIT_STATUS" | wc -l) files)"
    else
        print_ok "Working tree clean"
    fi

    if [[ $COMMIT_MODE ]]; then
        print_skipped "Release tag check"
    elif git tag --list | grep -q "^v${CURRENT_VERSION}$"; then
        print_warn "Tag v${CURRENT_VERSION} already exists in git"
    else
        print_ok "Tag v${CURRENT_VERSION} not yet created"
    fi
fi

HAVE_AUDIT=""
HAVE_OUTDATED=""
AUDIT_STEP="cargo audit (RustSec advisories, .cargo/audit.toml)"
OUTDATED_STEP="outdated dependencies"
step_planned "$AUDIT_STEP" && check_tool cargo-audit "security audit" && HAVE_AUDIT=1
if [[ ! $COMMIT_MODE ]] && step_planned "$OUTDATED_STEP"; then
    check_tool cargo-outdated "outdated-dependency check" && HAVE_OUTDATED=1
fi

# ─────────────────────────────────────────────────────────────────────────────
# Section: source hygiene
# ─────────────────────────────────────────────────────────────────────────────
print_section "Source hygiene"

# TODO/FIXME scan. tools/vendored is upstream's code as shipped (its own TODO
# comments included) and goes with the gpui_platform_web copy (the root
# Cargo.toml's [patch.crates-io]).
if step_wanted "TODO/FIXME comments"; then
    TODO_HITS=$(grep -rn --include="*.rs" --exclude-dir=target "TODO\|FIXME" . 2>/dev/null \
        | grep -v '^\./tools/vendored/' || true)
    if [ -n "$TODO_HITS" ]; then
        TODO_COUNT=$(printf "%s\n" "$TODO_HITS" | wc -l)
        print_warn "$TODO_COUNT TODO/FIXME comment(s) in source"
        printf "${DIM}%s${NC}\n" "$TODO_HITS" | head -5
        if [ "$TODO_COUNT" -gt 5 ]; then
            printf "${DIM}    ... (%d more)${NC}\n" "$((TODO_COUNT - 5))"
        fi
    else
        print_ok "No TODO/FIXME comments"
    fi
fi

# Panic-pattern scan (BLOCKING — runtime panics are forbidden in production)
#
# scripts/check_panic_patterns.py, over every workspace member's src/ (from
# `cargo metadata`, so a member added to the workspace is scanned without
# naming it here). It reads the code with comments and literals blanked, so a
# brace in a test's fixture string cannot hide the code after the test module,
# and it fails on a directory or file it cannot read; its docstring lists the
# patterns. A regex tripwire only: the authoritative panic check is the
# "Strict panic lints" section below, which runs clippy with the full
# panic-prone lint set using type-aware analysis. Its self-test runs the
# lexing and the test-module rules on a synthetic tree.
PANIC_SCAN_DIRS=$(jq -r '.workspace_root as $root | .packages[].manifest_path
    | ltrimstr($root + "/") | rtrimstr("Cargo.toml") + "src"' <<<"$WORKSPACE_METADATA")
if step_wanted "panic-pattern scan" python3 scripts/check_panic_patterns.py $PANIC_SCAN_DIRS; then
    if PANIC_HITS=$(python3 scripts/check_panic_patterns.py $PANIC_SCAN_DIRS 2>&1); then
        print_ok "No panic-inducing patterns"
    else
        print_fail "Panic-inducing pattern(s) in production code, or an unreadable input"
        printf "${DIM}%s${NC}\n" "$PANIC_HITS"
        printf "${RED}   Runtime panics are FORBIDDEN. Replace with Result/Option or checked_* arithmetic.${NC}\n" >&2
        step_stop
    fi
fi
run_check "panic-pattern scan: self-test" python3 scripts/check_panic_patterns.py --self-test
# The step cache's self-test (scripts/step_cache.sh, the include helper's
# among its cases), before the first step it could skip; --commit and --quick
# alone, as the full run uses no cache.
if [[ $COMMIT_MODE || $LIST_STEPS ]]; then
    run_check "step cache: self-test" bash scripts/step_cache.sh --self-test
fi

# native-theme's Linux feature set: every feature with code on Linux
# (`macos` and `windows` add none there; `linux` is `kde` + `portal`;
# `toml` implies `serde`, whose code holds the golden snapshot tests).
# native-theme's default is `palettes` alone, so on Linux the tests of its
# feature-gated modules (kde, gnome, freedesktop, rasterize, spinners, fonts,
# the watchers, the snapshots) are run only by the test legs below that name
# this set. The
# clippy leg below that names it is the only lint of the Linux-only ones (kde,
# gnome, freedesktop, the KDE and GNOME watchers); the cross-target
# `--all-features` clippy runs also lint the tests that are not Linux-only
# (the rasterizer's and the spinners', for two). The strict panic lints name
# the set for the library.
NT_FEATURES="kde,portal,system-icons,material-icons,lucide-icons,watch,svg-rasterize,system-fonts,text-width,text-search,toml,__reader-cases"

# ─────────────────────────────────────────────────────────────────────────────
# Section: cargo check
# ─────────────────────────────────────────────────────────────────────────────
print_section "cargo check"
for crate in $WORKSPACE_CRATES; do
    run_check "check ($crate)" cargo check -p "$crate" --all-targets
done

# ─────────────────────────────────────────────────────────────────────────────
# Section: CI's MSRV job
#
# scripts/msrv_checks.sh runs every check of ci.yml's `msrv` job, each on its
# toolchain (three: the workspace's rust-version, the egui connectors'
# toolchain, native-theme-gpui's rust-version) with warnings denied, the
# first through scripts/check_msrv_floor.sh, after checking that they are the
# job's and running check_msrv_floor.sh's self-test; a toolchain rustup does
# not list fails, since a gate nobody runs is not a gate. --commit and --quick only: the full run leaves them to --commit
# and CI, and --beside-ci runs only the check that the six are the job's;
# --quick keys the two at the workspace's rust-version (step_cached).
# Its EXIT trap deletes the workspace rust-version's build folder (the file's
# header says why); a later EXIT trap here must be merged into it.
# ─────────────────────────────────────────────────────────────────────────────
if [[ $COMMIT_MODE ]]; then
    print_section "MSRV (CI's msrv job)"
    msrv_checks
elif [[ $BESIDE_CI || $LIST_STEPS ]]; then
    print_section "MSRV (CI's msrv job)"
    run_check "MSRV: the six checks are ci.yml's msrv job" msrv_ci_check .github/workflows/ci.yml
fi

# ─────────────────────────────────────────────────────────────────────────────
# Section: feature combinations
#
# scripts/check_features.sh checks every workspace crate's library with no
# default features, with each feature alone and with all features (the
# coverage of `cargo hack check --each-feature`), and fails on an error or a
# warning. The per-crate loops above build the default set only, and a crate
# that stops compiling without one of its default features is otherwise first
# seen by the user who turns it off.
# Hard failure. CI, the publish gate and the nightly canary run the same
# script.
# ─────────────────────────────────────────────────────────────────────────────
print_section "Feature combinations"
run_check "feature combinations (every crate)" bash scripts/check_features.sh

# ─────────────────────────────────────────────────────────────────────────────
# Section: system-icons on macOS and Windows
#
# Both connectors enable `system-icons` by default, and its icon code imports
# the platform crates, so the feature must build alone on each platform. The
# platform readers and icon loaders compile only on their own target, so
# native-theme with all features is checked there too, with warnings denied:
# dead code or an unchecked result in them is invisible to a Linux build. A
# cross-target `cargo check` needs the target's standard library (and, for
# windows-gnu, the MinGW linker toolchain); where one is missing the check is
# skipped with a warning that says why, and the summary repeats it. CI runs
# the same checks: its Windows and macOS test legs the first two, on the
# platform itself, and its clippy job the egui connector's macOS check.
# ─────────────────────────────────────────────────────────────────────────────
print_section "system-icons (cross-target)"
if command -v rustup &>/dev/null; then
    INSTALLED_TARGETS=$(rustup target list --installed 2>/dev/null || true)
else
    INSTALLED_TARGETS=""
fi
# Whether the cross-target steps of the target $2 can run here ($1 names them
# in the warning where they cannot). --list-steps lists them on any host;
# --beside-ci asks for none that CI runs, and a missing target must fail one
# CI does not.
target_ready() {
    [[ $LIST_STEPS || $BESIDE_CI ]] && return 0
    if ! printf "%s\n" "$INSTALLED_TARGETS" | grep -qx "$2"; then
        print_warn "skipped $1 ($2): target not installed (rustup target add $2)"
        return 1
    fi
}
for target in x86_64-pc-windows-gnu x86_64-apple-darwin; do
    target_ready system-icons "$target" || continue
    if [[ ! $LIST_STEPS && ! $BESIDE_CI && $target = x86_64-pc-windows-gnu ]] \
        && ! command -v x86_64-w64-mingw32-gcc &>/dev/null; then
        print_warn "skipped system-icons ($target): x86_64-w64-mingw32-gcc not found"
        continue
    fi
    run_check "system-icons ($target)" \
        cargo check --target "$target" -p native-theme --no-default-features --features system-icons
    run_check "all features, -D warnings ($target)" \
        env -u CARGO_ENCODED_RUSTFLAGS RUSTFLAGS="-D warnings" cargo check --target "$target" -p native-theme --all-features
    if [ "$target" = "x86_64-apple-darwin" ]; then
        run_check "native-theme-egui, all targets ($target)" \
            cargo check --target "$target" -p native-theme-egui --all-targets --all-features
    fi
done

# clippy on the platform code: a Linux clippy run never sees the macOS and
# Windows branches, so lints in them (8 on macOS, 11 on Windows, found
# 2026-10-11) went unnoticed. Clippy builds no binary, so windows-msvc needs
# only its standard library, no linker. CI's clippy job runs the same five
# for both targets, the iced showcase's in its iced leg.
for target in x86_64-pc-windows-msvc x86_64-apple-darwin; do
    target_ready clippy "$target" || continue
    run_check "clippy, all features ($target)" \
        cargo clippy --target "$target" -p native-theme --all-targets --all-features -- -D warnings
    run_check "clippy, no default features ($target)" \
        cargo clippy --target "$target" -p native-theme --all-targets --no-default-features -- -D warnings
    # The OS probe (tools/os-probe, never published) is all platform code;
    # its crate root denies the strict panic lints, so this run holds them.
    run_check "clippy, os-probe ($target)" \
        cargo clippy --target "$target" -p native-theme-os-probe --all-targets -- -D warnings
    # The showcases' shared crate (tools/showcase-support, never published):
    # its window capture and the Retina nudge are macOS and Windows code,
    # which no showcase's own cross-target build can lint from Linux.
    run_check "clippy, showcase-support ($target)" \
        cargo clippy --target "$target" -p native-theme-showcase-support --all-targets -- -D warnings
    # The iced showcase's own macOS and Windows code (its capture through the
    # shared crate, the system icon sets), with iced_aw as the screenshot
    # workflow builds it.
    run_check "clippy, iced showcase ($target)" \
        cargo clippy --target "$target" -p native-theme-iced --example showcase-iced --features iced_aw -- -D warnings
done

# ─────────────────────────────────────────────────────────────────────────────
# Section: formatting
# ─────────────────────────────────────────────────────────────────────────────
print_section "Formatting"
run_check "cargo fmt (all crates)" cargo fmt --all

# ─────────────────────────────────────────────────────────────────────────────
# Section: clippy
# ─────────────────────────────────────────────────────────────────────────────
print_section "clippy (-D warnings)"
# The gpui connector with `native` and `watch` on top of its defaults, so
# `watch.rs` and the showcase's `watch` code are linted too; each is additive,
# and `cargo check` above builds the defaults alone.
for crate in $WORKSPACE_CRATES; do
    if [ "$crate" = "native-theme-gpui" ]; then
        run_check "clippy ($crate, native, watch)" \
            cargo clippy -p "$crate" --all-targets --features native,watch -- -D warnings
    else
        run_check "clippy ($crate)" cargo clippy -p "$crate" --all-targets -- -D warnings
    fi
    # The Linux features too, so the reader, icon and watcher code and their
    # tests are linted; the run above keeps the no-feature cfg branches.
    if [ "$crate" = "native-theme" ]; then
        run_check "clippy ($crate, Linux features)" \
            cargo clippy -p "$crate" --all-targets --features "$NT_FEATURES" -- -D warnings
    fi
done
# The gpui connector on GPUI Fast (its `gpui-fast` feature), which the loop's
# features leave off, with `native` and `watch` as in the loop.
run_check "clippy (native-theme-gpui, gpui-fast, native, watch)" \
    cargo clippy -p native-theme-gpui --all-targets --features gpui-fast,native,watch -- -D warnings
# The gpui connector with no feature but its engine, official GPUI (the feature
# `gpui-pre`), its showcase included: the showcase builds without `widgets` and
# the bundled icon sets (gpui-component's own widgets, and the connector's
# separator line drawn by the showcase), and only this run compiles that code.
run_check "clippy (native-theme-gpui, official GPUI alone)" \
    cargo clippy -p native-theme-gpui --all-targets --no-default-features --features gpui-pre -- -D warnings
# The gpui connector with its default features but `widgets`: the showcase's own
# menus and the icon code beside gpui-component's widgets, which the runs above
# leave out one or the other of.
GPUI_FEATURES_BUT_WIDGETS="gpui-pre,material-icons,lucide-icons,system-icons,svg-rasterize,system-fonts"
run_check "clippy (native-theme-gpui, default features but widgets)" \
    cargo clippy -p native-theme-gpui --all-targets --no-default-features --features "$GPUI_FEATURES_BUT_WIDGETS" -- -D warnings

# ─────────────────────────────────────────────────────────────────────────────
# Section: strict panic lints (library code and the three showcases)
#
# scripts/check_strict_panic.sh runs clippy with the type-aware panic-prone
# lints promoted to errors; the lint list and what each lint catches are
# there, and CI's clippy job runs the same script. Its results are kept apart
# from the clippy section's, so neither checks the workspace crates again
# for the other (its header says how).
#
# Scope: library targets (--lib), and the gpui, iced and egui showcase
# examples, applications the repo ships, which the no-panic rule covers as it
# covers the libraries. Tests and the other examples are exempt because they
# legitimately use .unwrap() / asserts for failure clarity and demo brevity.
# Bin targets (if any in the future) should be added to this list.
#
# `native-theme` is run with the full Linux feature set ($NT_FEATURES) so
# feature-gated modules (kde, portal, system-icons, freedesktop, spinners,
# watch) are checked; plain `--lib` misses them. ci.yml names the same features.
# ─────────────────────────────────────────────────────────────────────────────
print_section "Strict panic lints (library code and the three showcases)"
run_check "strict-panic (native-theme, Linux features)" \
    bash scripts/check_strict_panic.sh -p native-theme --lib --features "$NT_FEATURES"
run_check "strict-panic (native-theme, no features)" \
    bash scripts/check_strict_panic.sh -p native-theme --lib --no-default-features
# The macOS and Windows code, with each platform's features, the showcases'
# shared crate's capture code and the iced and egui showcases' own; CI's
# clippy job runs the first six, and its iced and its egui job each run
# their showcase's two, one per target, in one step. The targets are the
# cross-target clippy section's.
NT_PLATFORM_FEATURES="system-icons,material-icons,lucide-icons,watch,svg-rasterize,system-fonts,text-width,text-search,toml"
for target in x86_64-apple-darwin x86_64-pc-windows-msvc; do
    target_ready strict-panic "$target" || continue
    if [ "$target" = "x86_64-apple-darwin" ]; then
        platform_feature=macos
    else
        platform_feature=windows
    fi
    run_check "strict-panic (native-theme, $platform_feature features, $target)" \
        bash scripts/check_strict_panic.sh --target "$target" -p native-theme --lib --features "$platform_feature,$NT_PLATFORM_FEATURES"
    run_check "strict-panic (native-theme, no features, $target)" \
        bash scripts/check_strict_panic.sh --target "$target" -p native-theme --lib --no-default-features
    run_check "strict-panic (native-theme-showcase-support, $target)" \
        bash scripts/check_strict_panic.sh --target "$target" -p native-theme-showcase-support --lib
    # The iced showcase's macOS and Windows code (its capture through the
    # shared crate, the system icon sets, and on macOS the system menu bar),
    # with iced_aw as the screenshot workflow builds it.
    run_check "strict-panic (showcase-iced, iced_aw, $target)" \
        bash scripts/check_strict_panic.sh --target "$target" -p native-theme-iced --example showcase-iced --features iced_aw
    # The egui showcase's: on macOS its menus in the system menu bar, which no
    # Linux run compiles, and on Windows its build there, as the iced
    # showcase's; with every feature, as the screenshot script builds it.
    run_check "strict-panic (showcase-egui, all features, $target)" \
        bash scripts/check_strict_panic.sh --target "$target" -p native-theme-egui --example showcase-egui --all-features
done
run_check "strict-panic (native-theme-build)" \
    bash scripts/check_strict_panic.sh -p native-theme-build --lib
# With the optional features on top of the defaults, so `styles::aw` and
# `watch.rs` are linted too; nothing in the library is compiled only without one.
run_check "strict-panic (native-theme-iced, iced_aw, watch, native)" \
    bash scripts/check_strict_panic.sh -p native-theme-iced --lib --features iced_aw,watch,native
# Its showcase, with the connector's features, and in its default build with
# iced_aw, which it requires (its window menus are `widgets::menu`), whose
# code without watch and native the first run never compiles.
run_check "strict-panic (showcase-iced, iced_aw, watch, native)" \
    bash scripts/check_strict_panic.sh -p native-theme-iced --example showcase-iced --features iced_aw,watch,native
run_check "strict-panic (showcase-iced, default features, iced_aw)" \
    bash scripts/check_strict_panic.sh -p native-theme-iced --example showcase-iced --features iced_aw
# The gpui connector with `native` and `watch` too, so `watch.rs` is linted.
run_check "strict-panic (native-theme-gpui, native, watch)" \
    bash scripts/check_strict_panic.sh -p native-theme-gpui --lib --features native,watch
run_check "strict-panic (native-theme-gpui, gpui-fast, native, watch)" \
    bash scripts/check_strict_panic.sh -p native-theme-gpui --lib --features gpui-fast,native,watch
# Its showcase, with the connector's features, on each core.
run_check "strict-panic (showcase-gpui, native, watch)" \
    bash scripts/check_strict_panic.sh -p native-theme-gpui --example showcase-gpui --features native,watch
run_check "strict-panic (showcase-gpui, gpui-fast, native, watch)" \
    bash scripts/check_strict_panic.sh -p native-theme-gpui --example showcase-gpui --features gpui-fast,native,watch
run_check "strict-panic (native-theme-egui)" \
    bash scripts/check_strict_panic.sh -p native-theme-egui --lib --all-features
# Its showcase, with every feature, and without features, whose code without
# system-fonts the first run never compiles.
run_check "strict-panic (showcase-egui, all features)" \
    bash scripts/check_strict_panic.sh -p native-theme-egui --example showcase-egui --all-features
run_check "strict-panic (showcase-egui, no features)" \
    bash scripts/check_strict_panic.sh -p native-theme-egui --example showcase-egui --no-default-features
run_check "strict-panic (native-theme-egui-widgets)" \
    bash scripts/check_strict_panic.sh -p native-theme-egui-widgets --lib --all-features
# The OS probe is a binary; on Linux it is the stub, and its macOS and
# Windows code is held by the cross-target clippy runs above.
run_check "strict-panic (native-theme-os-probe)" \
    bash scripts/check_strict_panic.sh -p native-theme-os-probe --bins
# The test fixtures (tools/test-fixtures, never published) return each
# failure as an error, so a test fails on its own `?`.
run_check "strict-panic (native-theme-test-fixtures)" \
    bash scripts/check_strict_panic.sh -p native-theme-test-fixtures --lib
# The showcases' shared crate (tools/showcase-support, never published) is
# held to the library rule too: a showcase reports each error it returns.
run_check "strict-panic (native-theme-showcase-support)" \
    bash scripts/check_strict_panic.sh -p native-theme-showcase-support --lib

# ─────────────────────────────────────────────────────────────────────────────
# Section: tests
# ─────────────────────────────────────────────────────────────────────────────
print_section "Tests"
# The gpui connector with `native` and `watch` on top of its defaults:
# `on_theme_change`'s tests (they start no OS watcher) and the showcase's
# `watch` code. Each is additive, so the one leg covers the defaults too.
# The OS probe is a stub on Linux with no tests: it may pass none only while
# its test list is empty.
for crate in $WORKSPACE_CRATES; do
    if [ "$crate" = "native-theme-gpui" ]; then
        run_tests "test ($crate, native, watch)" cargo_tests -p "$crate" --features native,watch
    elif [ "$crate" = "native-theme-os-probe" ]; then
        probe_min=1
        if step_planned "test ($crate)" && ! cargo test -p "$crate" -- --list 2>/dev/null | grep -q ': test$'; then
            probe_min=0
        fi
        run_tests_min "$probe_min" "test ($crate)" cargo_tests -p "$crate"
    else
        run_tests "test ($crate)" cargo_tests -p "$crate"
    fi
done
# native-theme with its Linux features ($NT_FEATURES): the loop above runs it
# with none, which compiles out the KDE and GNOME readers, the freedesktop
# icon loader, the rasterizer, the spinners, the font lookup and the watchers,
# and tests/reader_kde.rs. On a host with Breeze and Adwaita installed the
# tests that need them run too; elsewhere they skip themselves.
run_tests "test (native-theme, Linux features)" \
    cargo_tests -p native-theme --features "$NT_FEATURES"
# K251's Noto Sans replay (native-theme/tests/text_width.rs) runs in the
# system's face only where it is the release the fixture records, and
# otherwise passes with a line "K251 replay skipped: <why>" in its captured
# output. A release is checked with the replay run: this step runs the test
# binary with its output shown and fails on that line.
k251_replay_ran() {
    local output
    if ! output=$(cargo test "$@" --test text_width -- --nocapture 2>&1); then
        printf "%s\n" "$output"
        return 1
    fi
    if printf "%s\n" "$output" | grep "K251 replay skipped:"; then
        return 1
    fi
}
run_check "K251 replay ran (native-theme, Linux features)" \
    k251_replay_ran -p native-theme --features "$NT_FEATURES"
# The iced connector's figures in Noto Sans (K251's widths, K257's and
# K258's natural widths and spaces, K259's rows, K260's forms, K263's ends
# of a label, K266's text tool buttons' heights, its Hack row in Hack, the
# width of K252's focus line; a drop-down's field, list and rows, K250's
# widths, a colour combo box's end, a space's width; the dialog title's ink
# at four fifths; the editable arrow's pixels right to left; a long group
# box title; the unflagged carets and the wrapped lines' carets and
# presses of a text area; the width of a bar's menu laid as a window below
# scale 1, which needs iced_aw, so the step runs with the features of the
# iced_aw, watch and native leg of the iced connector's configurations
# below; a table's header titles against its frame's rounded corners) are
# checked only where the face iced's font system draws Noto Sans in is
# static Noto Sans Regular (drop_down::tests::not_static_noto_sans), Hack
# in static Hack Regular for the Hack row (not_static_regular), and
# otherwise pass with a line "skipped: ... not static Noto Sans Regular"
# (or "Hack Regular") in their captured output; a tooltip's rows, in Fira
# Sans, where the system draws the family in Fira Sans, and otherwise with
# a line "skipped: ... not Fira Sans". A release is checked with them run: this step runs those tests
# with their output shown and fails on those lines.
iced_noto_figures_ran() {
    local output
    if ! output=$(cargo test -p native-theme-iced --lib --features iced_aw,watch,native -- --nocapture \
        widgets::drop_down::tests::echo_is_29_wide_as_k251_works_it_out \
        widgets::drop_down::tests::a_pair_kerned_across_a_word_break_is_measured_as_qt_kerns_it \
        widgets::drop_down::tests::a_line_of_two_scripts_is_boxed_by_its_items \
        widgets::drop_down::tests::k250s_texts_are_as_wide_as_qt_measures_them \
        widgets::drop_down::bounding::tests::the_shaping_language_chooses_k260s_form \
        widgets::drop_down::bounding::tests::a_text_is_shaped_in_qts_language \
        widgets::drop_down::bounding::tests::a_labels_end_is_read_as_qt_reads_it \
        widgets::button::tests::a_text_tool_button_is_k258s_width_from_7_to_14_pt \
        widgets::button::tests::a_text_tool_buttons_space_is_k258s_whatever_its_text \
        widgets::button::tests::k266s_text_tool_buttons_at_other_fonts \
        widgets::button::tests::k266s_text_tool_button_in_hack \
        widgets::tab_bar::tests::a_tabs_label_is_qts_natural_width_from_7_to_14_pt \
        widgets::tab_bar::tests::a_tabs_label_stands_on_k259s_row \
        widgets::tab_bar::tests::the_focus_line_follows_k252_from_7_to_14_pt \
        widgets::drop_down::tests::a_drop_downs_box_is_k254s_widget_its_field_1_inside \
        widgets::drop_down::tests::rows_are_30_and_reach_the_outer_edge \
        widgets::drop_down::tests::a_colour_combo_box_shows_its_colours \
        widgets::drop_down::tests::a_drop_down_sized_to_its_rows_ends_its_room_after_the_text \
        widgets::drop_down::tests::a_kde_drop_down_counts_no_rows_and_its_placeholder_as_k250_says \
        widgets::drop_down::tests::a_drop_down_measures_each_text_once_while_its_paragraph_stays \
        widgets::drop_down::bounding::tests::a_space_not_asked_as_qt_s_is_the_face_s_own \
        widgets::dialog::tests::at_four_fifths_the_titles_ink_lies_within_a_row_of_kdes \
        widgets::combo_box::tests::the_editable_arrow_is_its_inset_from_the_trailing_edge \
        widgets::group_box::tests::a_title_too_long_ends_inside_the_line \
        widgets::text_area::tests::an_areas_line_of_both_directions_flags_its_caret_as_k808_reads \
        widgets::text_area::tests::a_caret_after_a_wrapped_space_stands_at_the_next_lines_start_as_k1093_reads \
        widgets::text_area::tests::a_press_past_a_wrapped_lines_end_goes_where_k1095_reads \
        widgets::menu::tests::below_one_a_bars_menu_is_laid_as_a_window \
        widgets::menu::tests::below_one_an_own_bars_menu_is_laid_as_a_window \
        widgets::table::tests::every_table_keeps_inside_its_frames_corners \
        widgets::tooltip::tests::a_tip_s_lines_stand_on_qt_s_rows 2>&1); then
        printf "%s\n" "$output"
        return 1
    fi
    if printf "%s\n" "$output" | grep -E "not static (Noto Sans|Hack) Regular|not Fira Sans"; then
        return 1
    fi
    if ! printf "%s\n" "$output" | grep -q "test result: ok. 31 passed"; then
        printf "%s\n" "$output"
        return 1
    fi
}
run_check "Noto Sans figures ran (native-theme-iced)" iced_noto_figures_ran

# The egui connector's figures in Noto Sans (K251's widths, K257's natural
# widths, K258's spaces, K260's forms; src/fonts/bounding.rs) are checked only
# where kde-breeze's body face from the system is static Noto Sans Regular,
# of the revision measured for K257 and K258 (`tests::kde_body`), and
# otherwise pass with a line "skipped: ... not static Noto Sans Regular" in
# their captured output. The body label's three stated lines
# (`install_tests::a_kde_body_label_is_three_stated_lines_high`) hold only
# where the body face's own row is the stated line, and otherwise pass with a
# line "skipped: the body face's own row". A release is checked with them run:
# this step runs those tests with their output shown and fails on those lines.
egui_noto_figures_ran() {
    local output
    if ! output=$(cargo test -p native-theme-egui --lib --features system-fonts -- --nocapture \
        fonts::bounding::tests::kde_s_labels_are_as_wide_as_qt_sizes_them \
        fonts::bounding::tests::kde_s_space_is_as_wide_as_qt_measures_it \
        fonts::bounding::tests::kde_s_text_takes_the_locale_s_local_forms \
        fonts::bounding::tests::kde_s_texts_are_as_wide_as_qt_measures_them \
        install_tests::a_kde_body_label_is_three_stated_lines_high 2>&1); then
        printf "%s\n" "$output"
        return 1
    fi
    if printf "%s\n" "$output" | grep -E "not static Noto Sans Regular|skipped: the body face's own row"; then
        return 1
    fi
    if ! printf "%s\n" "$output" | grep -q "test result: ok. 5 passed"; then
        printf "%s\n" "$output"
        return 1
    fi
}
run_check "Noto Sans figures ran (native-theme-egui)" egui_noto_figures_ran

# The gpui connector's K251 check (src/widgets/bounding.rs,
# `kde_s_texts_are_as_wide_as_qt_measures_them`) asserts K250's widths only
# where the system's body face is static Noto Sans Regular, as on the
# measured desktop, and otherwise passes with a line "K251 gpui check
# skipped: <why>". A release is checked with it asserting: this step runs it
# with its output shown and fails on that line, and where it did not run.
# K257's and K258's widths (`natural_widths_and_the_space_are_qts`, a tab's
# `a_tabs_label_is_qts_natural_width_from_7_to_14_pt`) and K260's shaping
# language (`the_shaping_language_chooses_k260s_form`) are checked the same
# way, each on its own line. The modules exist on Linux and FreeBSD alone.
gpui_font_check_ran() {
    local test="$1" marker="$2" output
    if ! output=$(cargo test -p native-theme-gpui --lib -- --nocapture --exact "$test" 2>&1); then
        printf "%s\n" "$output"
        return 1
    fi
    if printf "%s\n" "$output" | grep "$marker"; then
        return 1
    fi
    if ! printf "%s\n" "$output" | grep -q "test result: ok. 1 passed"; then
        printf "%s\n" "$output"
        printf "the test %s did not run\n" "$test"
        return 1
    fi
}
# K323's face with variation axes (`a_variable_face_at_its_default_instance_is_measured`)
# asserts its widths only where the system's Adwaita Sans Regular is the
# very file K323 measured (its `head` revision and checksum), and otherwise
# passes with a line "K323 gpui check skipped: <why>". A release is not
# held to one font file's version (the ruling of 2026-12-26 on gpui writer
# 10's steps): this step runs it with its output shown, prints that line
# where it was skipped, and fails only where the test failed or did not run.
gpui_font_check_ran_or_skipped() {
    local test="$1" marker="$2" output
    if ! output=$(cargo test -p native-theme-gpui --lib -- --nocapture --exact "$test" 2>&1); then
        printf "%s\n" "$output"
        return 1
    fi
    printf "%s\n" "$output" | grep "$marker" || true
    if ! printf "%s\n" "$output" | grep -q "test result: ok. 1 passed"; then
        printf "%s\n" "$output"
        printf "the test %s did not run\n" "$test"
        return 1
    fi
}
# Three more of the gpui connector's figures in Noto Sans, a label ending in
# a tab, a return or a format character refused (K257), a text-only tool
# button's width (K258) and the date field's names' rows ending both at and
# short of their end at scale 1 (K265, K269), pass where the system's face
# is not static Noto Sans Regular with a line "Noto Sans figures skipped:
# <why>": this step runs the three with their output shown and fails on that
# line, and where not all three ran.
gpui_noto_figures_ran() {
    local output
    if ! output=$(cargo test -p native-theme-gpui --lib -- --nocapture --exact \
        widgets::bounding::tests::a_label_ending_in_a_tab_a_return_or_a_format_character_is_refused \
        widgets::tests::button::a_text_tool_button_is_k258s_width_from_7_to_14_pt \
        widgets::tests::date_field::at_scale_one_the_names_end_where_kdes_do 2>&1); then
        printf "%s\n" "$output"
        return 1
    fi
    if printf "%s\n" "$output" | grep "Noto Sans figures skipped:"; then
        return 1
    fi
    if ! printf "%s\n" "$output" | grep -q "test result: ok. 3 passed"; then
        printf "%s\n" "$output"
        return 1
    fi
}
if [[ $LIST_STEPS || $(uname -s) = Linux ]]; then
    run_check "K251 gpui check ran (native-theme-gpui)" gpui_font_check_ran \
        "widgets::bounding::tests::kde_s_texts_are_as_wide_as_qt_measures_them" \
        "K251 gpui check skipped:"
    run_check "K257 gpui check ran (native-theme-gpui)" gpui_font_check_ran \
        "widgets::bounding::tests::natural_widths_and_the_space_are_qts" \
        "K257 gpui check skipped:"
    run_check "K257 gpui tab check ran (native-theme-gpui)" gpui_font_check_ran \
        "widgets::tests::tab_underline::a_tabs_label_is_qts_natural_width_from_7_to_14_pt" \
        "K257 gpui tab check skipped:"
    run_check "K260 gpui check ran (native-theme-gpui)" gpui_font_check_ran \
        "widgets::bounding::tests::the_shaping_language_chooses_k260s_form" \
        "K260 gpui check skipped:"
    run_check "K323 gpui check ran or was skipped (native-theme-gpui)" gpui_font_check_ran_or_skipped \
        "widgets::bounding::tests::a_variable_face_at_its_default_instance_is_measured" \
        "K323 gpui check skipped:"
    run_check "K323 Noto gpui check ran or was skipped (native-theme-gpui)" gpui_font_check_ran_or_skipped \
        "widgets::bounding::tests::a_text_of_several_items_is_as_wide_as_qt_boxes_it" \
        "K323 Noto gpui check skipped:"
    run_check "Noto Sans figures ran (native-theme-gpui)" gpui_noto_figures_ran
else
    print_info "skipped the K251, K257, K260 and K323 gpui checks and its Noto Sans figures (native-theme-gpui): their modules are Linux and FreeBSD only"
fi
# The freedesktop stem index against freedesktop-icons' unfiltered lookup over
# the host's installed Breeze and Adwaita themes: `#[ignore]`d for its run time
# (~30-50 s), so the per-commit subset leaves it to the full run. On a host
# with none of breeze, breeze-dark and Adwaita installed it checks nothing and
# passes (it prints "skipped" to its captured output). The freedesktop module
# exists on Linux only, where elsewhere the filter would match no test.
if [[ $COMMIT_MODE ]]; then
    printf "${DIM}test (native-theme, Linux features, stem index)${NC}\n"
    print_skipped "test (native-theme, Linux features, stem index)"
elif [[ ! $LIST_STEPS && $(uname -s) != Linux ]]; then
    print_info "skipped test (native-theme, Linux features, stem index): the freedesktop module is Linux-only"
else
    run_tests "test (native-theme, Linux features, stem index)" \
        cargo test -p native-theme --features "$NT_FEATURES" --lib -- --ignored \
        freedesktop::tests::indexed_lookup_matches_the_unfiltered_lookup_on_installed_themes
fi
# The loop above runs the gpui connector with its default features, which
# include `svg-rasterize`; its tests for the SVG path without rasterization only
# compile without it, so they run with no feature but the engine, official
# GPUI (the feature `gpui-pre`).
run_tests "test (native-theme-gpui, official GPUI alone)" \
    cargo_tests -p native-theme-gpui --lib --no-default-features --features gpui-pre
# With the default features but `widgets`, the showcase's tests of its own menus
# included. `--all-targets` leaves the doctests out: the loop above runs them.
run_tests "test (native-theme-gpui, default features but widgets)" \
    cargo_tests -p native-theme-gpui --all-targets --no-default-features --features "$GPUI_FEATURES_BUT_WIDGETS"
# The gpui connector on GPUI Fast, with `native` and `watch` as above: a
# second GPUI core and platform layer to build, so the per-commit subset
# leaves it to the full run and CI. `--all-targets` leaves the doctests out,
# so they have a step of their own: none names `gpui::`, all go through
# `gpui_kit`, so they compile on either core.
if [[ $COMMIT_MODE ]]; then
    printf "${DIM}test (native-theme-gpui, gpui-fast, native, watch)${NC}\n"
    print_skipped "test (native-theme-gpui, gpui-fast, native, watch)"
    printf "${DIM}test (native-theme-gpui, gpui-fast, native, watch, doctests)${NC}\n"
    print_skipped "test (native-theme-gpui, gpui-fast, native, watch, doctests)"
    printf "${DIM}test (gpui showcase, gpui-fast, default features but widgets)${NC}\n"
    print_skipped "test (gpui showcase, gpui-fast, default features but widgets)"
else
    run_tests "test (native-theme-gpui, gpui-fast, native, watch)" \
        cargo_tests -p native-theme-gpui --features gpui-fast,native,watch --all-targets
    run_tests "test (native-theme-gpui, gpui-fast, native, watch, doctests)" \
        cargo test --doc -p native-theme-gpui --features gpui-fast,native,watch
    # The showcase's tests that read painted glyphs, which GPUI Fast alone
    # gives, of the menus and the table it draws without `widgets`.
    run_tests "test (gpui showcase, gpui-fast, default features but widgets)" \
        cargo_tests -p native-theme-gpui --example showcase-gpui --no-default-features --features "${GPUI_FEATURES_BUT_WIDGETS/gpui-pre/gpui-fast}"
fi

# ─────────────────────────────────────────────────────────────────────────────
# Section: iced connector configurations
#
# The per-crate loops above run the connector with its default features only,
# which leave the showcase out (it requires `iced_aw`). Its other supported
# configurations are gated here: `--no-default-features` (no icon or
# system-font support), tested; `--features iced_aw,watch,native`, tested,
# the showcase's tests among them, and held to listing them; the showcase's
# own tests in its default build, `--features iced_aw`; and the showcase's
# required features alone, linted (below). `iced_aw,watch,native` is the
# optional widget set the showcase renders, `theme_changes()` with its tests
# and the showcase's `watch` code, and the OS readers. The `watch` tests start
# no OS watcher, and on Linux the tests read the OS theme with or without
# `native` (the dev-dependencies turn on native-theme's `linux`), a read that
# cannot fail there: with no reader it is the platform preset. Same hard class
# as the connector's default test and clippy checks. .github/workflows/ci.yml
# runs the same test, listing and clippy commands, so no configuration
# reaches a release that CI never saw.
# ─────────────────────────────────────────────────────────────────────────────
print_section "iced connector configurations"
run_tests "test (native-theme-iced, no features)" \
    cargo_tests -p native-theme-iced --no-default-features
run_tests "test (native-theme-iced, iced_aw, watch, native)" \
    cargo_tests -p native-theme-iced --features iced_aw,watch,native
# The showcase requires iced_aw (its window menus are `widgets::menu`): a
# run without it leaves the showcase out unasked, so the leg above is held
# to having run the showcase's own tests, counted from its test list.
run_tests "test (iced showcase, default features, iced_aw)" \
    cargo_tests -p native-theme-iced --features iced_aw --example showcase-iced
run_check "test count (iced showcase, iced_aw, watch, native)" \
    bash scripts/check_tests_listed.sh -p native-theme-iced --features iced_aw,watch,native --example showcase-iced
run_check "clippy (native-theme-iced, iced_aw, watch, native)" \
    cargo clippy -p native-theme-iced --all-targets --features iced_aw,watch,native -- -D warnings
# The `Spinner` without the bundled icon sets: the showcase's required
# features alone, which leave the `material-icons`-gated tests out, so an
# import only they use warns where no other run sees it.
run_check "clippy (native-theme-iced, the showcase's required features)" \
    cargo clippy -p native-theme-iced --all-targets --no-default-features --features widgets,spinner,system-fonts,advanced-shaping,iced_aw -- -D warnings

# ─────────────────────────────────────────────────────────────────────────────
# Section: egui connector configurations
#
# The per-crate loops above run the connector with its default features only.
# Its other two supported configurations are gated here: `--no-default-features`
# (no icon or system-font support) and `--all-features` (`svg-rasterize` and
# `watch` too) (spec §11); Task 37 adds the same two to CI. `cargo tree -d`
# must list no second `skrifa`: this crate names skrifa at epaint's own
# requirement so that one parser serves both (spec §11, §13 T7).
# ─────────────────────────────────────────────────────────────────────────────
print_section "egui connector configurations"
run_tests "test (native-theme-egui, no features)" \
    cargo_tests -p native-theme-egui --no-default-features
run_tests "test (native-theme-egui, all features)" \
    cargo_tests -p native-theme-egui --all-features
run_check "clippy (native-theme-egui, all features)" \
    cargo clippy -p native-theme-egui --all-targets --all-features -- -D warnings
run_check "one skrifa (native-theme-egui)" \
    bash -c 'out=$(cargo tree -p native-theme-egui --target all -d) && ! grep -q "^skrifa " <<<"$out"'
# The companion widget crate forwards the connector's features one to one, so it
# has the same two further configurations.
run_tests "test (native-theme-egui-widgets, no features)" \
    cargo_tests -p native-theme-egui-widgets --no-default-features
run_tests "test (native-theme-egui-widgets, all features)" \
    cargo_tests -p native-theme-egui-widgets --all-features
run_check "clippy (native-theme-egui-widgets, all features)" \
    cargo clippy -p native-theme-egui-widgets --all-targets --all-features -- -D warnings
# The date picker's names' ends at scale 1 in Noto Sans (K265, K269;
# src/tests/date_picker.rs) are checked only where the system's Noto Sans is
# static Noto Sans Regular, and otherwise pass with a line "skipped: ... not
# static Noto Sans Regular" in their captured output. A release is checked
# with them run: this step runs the test with its output shown and fails on
# that line.
egui_widgets_noto_figures_ran() {
    local output
    if ! output=$(cargo test -p native-theme-egui-widgets --lib --all-features -- --nocapture \
        tests::date_picker::at_scale_one_the_names_end_by_kdes_rule 2>&1); then
        printf "%s\n" "$output"
        return 1
    fi
    if printf "%s\n" "$output" | grep "not static Noto Sans Regular"; then
        return 1
    fi
    if ! printf "%s\n" "$output" | grep -q "test result: ok. 1 passed"; then
        printf "%s\n" "$output"
        return 1
    fi
}
run_check "Noto Sans figures ran (native-theme-egui-widgets)" egui_widgets_noto_figures_ran

# ─────────────────────────────────────────────────────────────────────────────
# Section: the connectors' tests on this host (--beside-ci alone)
#
# CI runs every test of the connectors, but on a runner without a GPU adapter
# (NT_NO_GPU=1), a desktop's icon themes or its fonts, where a test that needs
# one skips itself and passes, or checks the presets and the faces the runner
# has. Such tests are in the libraries, in the showcases (the iced one's
# `the_spinner_comes_from_the_chosen_icon_theme` and
# `the_status_bar_names_the_drawn_family`, for two) and in the egui
# connector's tests/every_theme_maps.rs, which maps every preset with the
# faces the system has; they also check what CI can, so no list of them is
# kept: each of these targets runs once here, the libraries in the features
# the steps above built them with, the showcases with every feature CI tests
# them with, the gpui connector's library and showcase on both cores. The
# full run has them among its other test steps.
# ─────────────────────────────────────────────────────────────────────────────
if [[ $BESIDE_CI || $LIST_STEPS ]]; then
    print_section "The connectors' tests on this host"
    run_tests "host tests (native-theme-gpui, library)" \
        cargo test -p native-theme-gpui --lib
    run_tests "host tests (native-theme-gpui, gpui-fast, library)" \
        cargo test -p native-theme-gpui --lib --features gpui-fast,native,watch
    run_tests "host tests (gpui showcase)" \
        cargo test -p native-theme-gpui --example showcase-gpui --features native,watch
    run_tests "host tests (gpui showcase, gpui-fast)" \
        cargo test -p native-theme-gpui --example showcase-gpui --features gpui-fast,native,watch
    run_tests "host tests (native-theme-iced, library)" \
        cargo test -p native-theme-iced --lib --features iced_aw,watch,native
    run_tests "host tests (iced showcase)" \
        cargo test -p native-theme-iced --example showcase-iced --features iced_aw,watch,native
    run_tests "host tests (native-theme-egui, library)" \
        cargo test -p native-theme-egui --lib --features system-fonts
    run_tests "host tests (native-theme-egui, every theme maps)" \
        cargo test -p native-theme-egui --test every_theme_maps --all-features
    run_tests "host tests (egui showcase)" \
        cargo test -p native-theme-egui --example showcase-egui --all-features
    run_tests "host tests (native-theme-egui-widgets, library)" \
        cargo test -p native-theme-egui-widgets --lib --all-features
fi

# ─────────────────────────────────────────────────────────────────────────────
# Section: the showcases and the connectors in CI's runner environment
#
# The showcases' tests read the desktop they run on: the platform preset, the
# system icon theme, the system fonts and fc-match's substitutes, and so do
# the connectors' own tests, through the fonts and icons their widgets draw
# with. CI's
# ubuntu-latest runner has no desktop session and other fonts than a
# developer's desktop, so a test that holds only on this host's desktop fails
# there: in run 40041829633 the egui showcase's side panel widened to the
# icon-theme drop-down's reason for an undetected theme, past the window, and
# twelve tests failed that passed here. scripts/run_in_runner_env.sh runs each
# test binary in that environment (its header gives the evidence for each
# part). Each leg is one of the `cargo test` commands of ci.yml's
# test-connectors job, as it stands there: each connector's library, its
# integration tests, its doctests and its showcase (the showcases are
# `test = true`, so a run with no target named runs theirs where their
# required features are on), in every configuration the job tests: iced with
# its defaults, none, and iced_aw, watch and native, and its showcase with
# iced_aw, which it requires; gpui with its defaults, official GPUI alone,
# the default features but widgets, native and watch, and on GPUI Fast with
# native and watch, and its showcase there with the default features but
# widgets; egui and the egui widgets each with their defaults, none and all.
# In run 52315536292 every connector job failed in its first step, on Noto
# Sans and Breeze's icons this host has and the runner lacks, so none of
# the steps after it ran there. The per-commit subset skips the two GPUI Fast
# legs, as it skips the GPUI Fast test legs that build them: there only the
# full run and CI check GPUI Fast in the runner's environment. The egui showcase's `native` reads the desktop
# (the KDE and portal readers): the environment has no desktop name, kdeglobals
# or session bus, the runner no desktop session (the installed software of its
# image, Ubuntu 24.04 20261012.334, names none), and this host has no
# /etc/xdg/kdeglobals; a test that asserted this KDE desktop's kde-breeze
# preset passed here and failed in the environment, which gave adwaita
# (2026-10-24). The first run downloads the runner's font packages into
# target/runner-env/. Linux only: the environment is fontconfig's and the
# freedesktop desktops'. The environment is prepared first: where its
# packages can be neither fetched from either server nor found cached (the
# script's exit 75), the legs are skipped with a warning, since a
# release gate does not fail because a server is out of reach and CI runs
# these tests on the runner itself. Exit 75 is an outage alone (no
# connection, a timeout, a transfer closed early, a 5xx, 408 or 429 answer);
# any other failure is hard: a pin both servers answer 4xx for, a file that cannot be written or extracted, a
# package whose SHA-256 differs.
# ─────────────────────────────────────────────────────────────────────────────
print_section "Showcases and connectors in CI's runner environment"
runner_env_status=0
if [[ $LIST_STEPS || $(uname -s) = Linux ]] \
    && step_wanted "CI's runner environment, prepared" scripts/run_in_runner_env.sh --prepare; then
    runner_env_start=$SECONDS
    set +e
    runner_env_output=$(scripts/run_in_runner_env.sh --prepare 2>&1)
    runner_env_status=$?
    set -e
fi
if [[ ! $LIST_STEPS && $(uname -s) != Linux ]]; then
    print_info "skipped the showcases and connectors in CI's runner environment: it is a Linux runner's"
elif [ "$runner_env_status" -eq 75 ]; then
    printf "%s\n" "$runner_env_output" >&2
    print_warn "showcases and connectors in CI's runner environment: not run, the runner's font and icon packages could be neither fetched nor found in target/runner-env/debs, so the showcase and connector tests were not checked against CI's fonts, icon themes and desktop (CI checks them)" \
        "$(format_elapsed "$((SECONDS - runner_env_start))")" "soft"
elif [ "$runner_env_status" -ne 0 ]; then
    printf "%s\n" "$runner_env_output" >&2
    print_fail "CI's runner environment (scripts/run_in_runner_env.sh --prepare)" \
        "$(format_elapsed "$((SECONDS - runner_env_start))")"
    step_stop
else
    run_tests "test (native-theme-iced, runner environment)" \
        scripts/run_in_runner_env.sh test -p native-theme-iced
    run_tests "test (native-theme-iced, no features, runner environment)" \
        scripts/run_in_runner_env.sh test -p native-theme-iced --no-default-features
    run_tests "test (native-theme-iced, iced_aw, watch, native, runner environment)" \
        scripts/run_in_runner_env.sh test -p native-theme-iced --features iced_aw,watch,native
    run_tests "test (iced showcase, iced_aw, runner environment)" \
        scripts/run_in_runner_env.sh test -p native-theme-iced --features iced_aw --example showcase-iced
    run_tests "test (native-theme-gpui, runner environment)" \
        scripts/run_in_runner_env.sh test -p native-theme-gpui
    run_tests "test (native-theme-gpui, official GPUI alone, runner environment)" \
        scripts/run_in_runner_env.sh test -p native-theme-gpui --lib --no-default-features --features gpui-pre
    run_tests "test (native-theme-gpui, default features but widgets, runner environment)" \
        scripts/run_in_runner_env.sh test -p native-theme-gpui --all-targets --no-default-features --features "$GPUI_FEATURES_BUT_WIDGETS"
    run_tests "test (native-theme-gpui, native, watch, runner environment)" \
        scripts/run_in_runner_env.sh test -p native-theme-gpui --features native,watch
    if [[ $COMMIT_MODE ]]; then
        printf "${DIM}test (native-theme-gpui, gpui-fast, native, watch, runner environment)${NC}\n"
        print_skipped "test (native-theme-gpui, gpui-fast, native, watch, runner environment)"
        printf "${DIM}test (gpui showcase, gpui-fast, default features but widgets, runner environment)${NC}\n"
        print_skipped "test (gpui showcase, gpui-fast, default features but widgets, runner environment)"
    else
        run_tests "test (native-theme-gpui, gpui-fast, native, watch, runner environment)" \
            scripts/run_in_runner_env.sh test -p native-theme-gpui --features gpui-fast,native,watch --all-targets
        run_tests "test (gpui showcase, gpui-fast, default features but widgets, runner environment)" \
            scripts/run_in_runner_env.sh test -p native-theme-gpui --example showcase-gpui --no-default-features --features "${GPUI_FEATURES_BUT_WIDGETS/gpui-pre/gpui-fast}"
    fi
    run_tests "test (native-theme-egui, runner environment)" \
        scripts/run_in_runner_env.sh test -p native-theme-egui
    run_tests "test (native-theme-egui, no features, runner environment)" \
        scripts/run_in_runner_env.sh test -p native-theme-egui --no-default-features
    run_tests "test (native-theme-egui, all features, runner environment)" \
        scripts/run_in_runner_env.sh test -p native-theme-egui --all-features
    run_tests "test (native-theme-egui-widgets, runner environment)" \
        scripts/run_in_runner_env.sh test -p native-theme-egui-widgets
    run_tests "test (native-theme-egui-widgets, no features, runner environment)" \
        scripts/run_in_runner_env.sh test -p native-theme-egui-widgets --no-default-features
    run_tests "test (native-theme-egui-widgets, all features, runner environment)" \
        scripts/run_in_runner_env.sh test -p native-theme-egui-widgets --all-features
fi

# ─────────────────────────────────────────────────────────────────────────────
# Section: examples (only crates with an examples/ directory)
# ─────────────────────────────────────────────────────────────────────────────
EXAMPLES_PRINTED=0
for crate in $WORKSPACE_CRATES; do
    manifest=$(jq -r --arg name "$crate" '.packages[] | select(.name == $name) | .manifest_path' \
        <<<"$WORKSPACE_METADATA")
    if [ ! -d "$(dirname "$manifest")/examples" ]; then
        continue
    fi
    if [ "$EXAMPLES_PRINTED" -eq 0 ]; then
        print_section "Examples"
        EXAMPLES_PRINTED=1
    fi
    run_check "examples ($crate)" cargo build -p "$crate" --examples
done

# ─────────────────────────────────────────────────────────────────────────────
# Section: release check
#
# The checks, lints, tests and docs above build with debug assertions on, so
# code that compiles only with them passes them all and fails in a user's
# release build (native-theme-iced used iced's renderer for `()`, which iced
# has in debug builds alone, for a day, 2026-12-16). Every workspace crate and
# the showcases with the default features, the gpui connector and its showcase
# again on GPUI Fast, the core the default features leave out, and the iced
# showcase with iced_aw, which they leave out too: cargo skips, unasked, an
# example whose required features are off. Only a check: nothing is optimised
# or linked. Its artifacts are the release profile's own, shared with no step
# above, so --quick leaves it to --commit.
# ─────────────────────────────────────────────────────────────────────────────
print_section "Release check"
if [[ $QUICK_MODE ]]; then
    print_skipped "Release check"
else
    run_check "release check (workspace, examples)" \
        cargo check --release --workspace --lib --bins --examples
    run_check "release check (native-theme-gpui, gpui-fast, examples)" \
        cargo check --release -p native-theme-gpui --lib --examples --features gpui-fast
    run_check "release check (native-theme-iced, iced_aw, examples)" \
        cargo check --release -p native-theme-iced --examples --features iced_aw
fi

# ─────────────────────────────────────────────────────────────────────────────
# Section: widget coverage
#
# scripts/check_widget_coverage.py reads the toolkits' own sources through
# `cargo metadata` (the iced manifest with `--features iced_aw`, so the
# optional dependency is in the graph) and fails when an upstream release adds
# a widget that no showcase renders or docs/showcase-exceptions.toml
# excepts, or when an exception has gone stale. Its `tomllib` import puts the
# floor at Python 3.11: a missing or older interpreter fails the check rather
# than skipping it, since a gate nobody runs is not a gate. CI and the nightly
# dependency canary run the same script.
#
# scripts/check_connector_parity.py, under the same floor, reads the three
# connectors' crate-root functions and those of the public modules they
# share against the 0.8.0 model (native-theme/src/), and fails on a read
# the model lacks, on a function of any class present in one connector and
# absent from a sibling or present there under another signature, unless
# scripts/connector_parity_exceptions.toml lists it with its reason, or on a
# stale exception. Its self-test plants each violation in a synthetic tree.
#
# scripts/check_readme_versions.py, under the same floor, fails on a
# `native-theme` or `native-theme-*` dependency a README states in a `toml`
# block that does not name the workspace version's `major.minor`; the release
# bump moves every README at once, and the check holds them there. It also
# fails on a crate a README's Rust code names that none of its `toml` blocks
# depends on: the doctests see the crate's own dependencies, a reader only
# those the README states. The same holds for the doc examples under each
# crate's src/, which may name only what its README states and the crate.
# ─────────────────────────────────────────────────────────────────────────────
print_section "Widget coverage"
if ! command -v python3 &>/dev/null; then
    print_fail "python3 not found — scripts/check_widget_coverage.py, scripts/check_connector_parity.py, scripts/check_readme_versions.py, scripts/check_preset_citations.py, scripts/check_unstated_properties.py and scripts/check_contrast.py need Python 3.11+"
    exit 1
fi
if ! python3 -c 'import sys; sys.exit(0 if sys.version_info >= (3, 11) else 1)'; then
    PYTHON_VERSION=$(python3 -c 'import sys; print("%d.%d" % sys.version_info[:2])')
    print_fail "python3 is $PYTHON_VERSION — scripts/check_widget_coverage.py, scripts/check_connector_parity.py, scripts/check_readme_versions.py, scripts/check_preset_citations.py, scripts/check_unstated_properties.py and scripts/check_contrast.py need 3.11+ (tomllib)"
    exit 1
fi
run_check "widget coverage (gpui · iced_widget · iced_aw · egui · egui_ui · egui_extras)" \
    python3 scripts/check_widget_coverage.py
run_check "widget coverage: self-test" \
    python3 scripts/check_widget_coverage.py --self-test
run_check "connector parity: functions and signatures (iced · gpui · egui)" \
    python3 scripts/check_connector_parity.py
run_check "connector parity: self-test" \
    python3 scripts/check_connector_parity.py --self-test
run_check "README versions and crates: native-theme* dependencies name the workspace's minor, the code names only stated crates" \
    python3 scripts/check_readme_versions.py
run_check "README versions: self-test" \
    python3 scripts/check_readme_versions.py --self-test

# ─────────────────────────────────────────────────────────────────────────────
# Section: showcase parity (static modes)
#
# scripts/check_showcase_parity.py compares the three showcases' layout dumps
# and captures, which are taken on a display, so that comparison is not part
# of this script. Its two static modes need neither and run here: `--check-list`
# validates docs/showcase-elements.toml (a `leaves` key, the 0.7.2 model's, is
# refused) and the `[parity]` exceptions against the list and the presets (an unknown
# element, property, preset or run, an overlapping scope, a group without a
# reason), and `--self-test` runs the comparator's own scenarios on synthetic
# dumps and captures, which needs Pillow. CI runs the same two.
# ─────────────────────────────────────────────────────────────────────────────
print_section "Showcase parity (static)"
run_check "showcase parity: element list and exceptions" \
    python3 scripts/check_showcase_parity.py --check-list
run_check "showcase parity: comparator self-test" \
    python3 scripts/check_showcase_parity.py --self-test

# ─────────────────────────────────────────────────────────────────────────────
# Section: data documents
#
# The two checks of the data documents, under the Python floor above (both
# import `tomllib`), each with its self-test:
# scripts/check_todo_citations.py fails on a preset key path in docs/todo.md
# that names no key of its 0.7.2 preset (read at the tag v0.7.2), or a preset
# line citation no commit dates;
# scripts/check_preset_citations.py reads the 0.8.0 builders' platform-facts
# citations and fails on a builder it cannot read. CI runs the same four.
# ─────────────────────────────────────────────────────────────────────────────
print_section "Data documents"
run_check "data documents: docs/todo.md cites preset values by key path" \
    python3 scripts/check_todo_citations.py
run_check "data documents: todo citations self-test" \
    python3 scripts/check_todo_citations.py --self-test
run_check "data documents: preset comments' platform-facts citations read" \
    python3 scripts/check_preset_citations.py
run_check "data documents: preset citations self-test" \
    python3 scripts/check_preset_citations.py --self-test

# ─────────────────────────────────────────────────────────────────────────────
# Section: known errors
#
# scripts/check_known_errors.py (docs/archive/todo_v0.8.3_kde-spec.md §5, items 3 and
# 4). The full run checks the release of Cargo.toml's version: it fails while
# an `[error]` or a `[measure]` of that version or an earlier one is open in
# docs/todo.md, a fact row of the version's presets has no entry in
# docs/value-findings.toml, an entry gone since the last release has no line
# in docs/archive/todo_closed.md, or the CHANGELOG's count of values without a
# platform source is not the counted one. It reads the last release's tag from
# git. --commit and --quick check only the form of docs/todo.md's classes and
# of docs/value-findings.toml and print the numbers (whole, every run would be
# red while the work goes on), as CI does. The self-test in every mode.
# ─────────────────────────────────────────────────────────────────────────────
print_section "Known errors"
if [[ $COMMIT_MODE || $LIST_STEPS ]]; then
    run_check "known errors: the form of the classes and the findings" \
        python3 -I scripts/check_known_errors.py --form
fi
if [[ $COMMIT_MODE ]]; then
    while IFS= read -r known_errors_line; do
        print_info "$known_errors_line"
    done < <(python3 -I scripts/check_known_errors.py --form 2>&1 | grep -v '^form: ')
fi
if [[ ! $COMMIT_MODE ]]; then
    run_check "known errors: none open for this release" \
        python3 -I scripts/check_known_errors.py
fi
run_check "known errors: self-test" \
    python3 -I scripts/check_known_errors.py --self-test

# ─────────────────────────────────────────────────────────────────────────────
# Section: the compatibility run's self-test
#
# scripts/update_compatibility.sh in a synthetic repository, its cargo a stub;
# whether the claims hold is the release-only section "Compatibility claims".
# ─────────────────────────────────────────────────────────────────────────────
print_section "Compatibility run"
run_check "compatibility run: self-test" \
    bash scripts/update_compatibility.sh --self-test

# ─────────────────────────────────────────────────────────────────────────────
# Section: this script against CI
#
# scripts/check_ci_split.py reads ci.yml, this script's --list-steps and
# scripts/ci_split.toml, and fails on a step of this script that CI does not
# run and that the table does not leave to --beside-ci, so that no step is
# dropped from a release unseen. scripts/check_release_self_test.py runs this
# script, whole and with --beside-ci, on stubs of cargo, rustup, python3 and
# bash that only record their arguments, and fails where a listed step is not
# made or its command not run. CI runs the same three.
# ─────────────────────────────────────────────────────────────────────────────
print_section "This script against CI"
run_check "CI split: every step runs in CI or in --beside-ci" \
    python3 -I scripts/check_ci_split.py
run_check "CI split: self-test" \
    python3 -I scripts/check_ci_split.py --self-test
run_check "this script makes the steps it lists: self-test" \
    python3 -I scripts/check_release_self_test.py

# ─────────────────────────────────────────────────────────────────────────────
# Section: unstated properties
#
# scripts/check_unstated_properties.py (docs/todo_v0.8.3_correct-values-rationale.md
# C7, check 4). A property one corrected preset leaves out and another states
# is named in docs/unstated-properties.toml. The full run fails on its open
# questions too; --commit and --quick, and CI, check that each is named and
# the record holds.
# ─────────────────────────────────────────────────────────────────────────────
print_section "Unstated properties"
if [[ $COMMIT_MODE ]]; then
    run_check "unstated properties: each has its reason or its question" \
        python3 -I scripts/check_unstated_properties.py --form
else
    run_check "unstated properties: each has its reason" \
        python3 -I scripts/check_unstated_properties.py
fi
run_check "unstated properties: self-test" \
    python3 -I scripts/check_unstated_properties.py --self-test

# ─────────────────────────────────────────────────────────────────────────────
# Section: contrast
#
# scripts/check_contrast.py (docs/todo.md, backlog 3649). A text of a corrected
# preset below WCAG AA's 4.5 is named in docs/contrast.toml, as the platform's
# own colours or as an open question, and so is a text whose colour a preset
# leaves out. The full run fails on the open questions too, those of the
# bundled palettes among them; --commit and --quick, and CI, check that each is
# named and the record holds. The palettes over the presets need a build: CI's
# parity job alone writes and reads them, on every commit it tests, the tag's
# among them (publish.yml calls ci.yml).
# ─────────────────────────────────────────────────────────────────────────────
print_section "Contrast"
if [[ $COMMIT_MODE ]]; then
    run_check "contrast: each text below 4.5 is judged or open" \
        python3 -I scripts/check_contrast.py --form
else
    run_check "contrast: each text below 4.5 is judged" \
        python3 -I scripts/check_contrast.py
fi
print_info "the bundled palettes over the presets: left to CI's parity job"
run_check "contrast: self-test" \
    python3 -I scripts/check_contrast.py --self-test

# ─────────────────────────────────────────────────────────────────────────────
# Section: docs
# ─────────────────────────────────────────────────────────────────────────────
print_section "Docs"
# CI, the nightly canary and the publish gate all document with
# RUSTDOCFLAGS=-Dwarnings, so this gate does too: without it a broken
# intra-doc link is green here and red at tag time. Each crate is documented
# with its private items too (`--document-private-items`), so a broken link or
# a rustdoc warning in a private item's docs fails as well; a public item's
# link to a private one still fails, as `rustdoc::private_intra_doc_links`
# fires in both modes. One run per crate covers both: two configurations of
# one crate re-document each other on every run, as they share
# `target/doc/<crate>`. native-theme keeps two: its public API with no
# features (its default build), and its private items with its Linux
# features, as its test leg.
for crate in $WORKSPACE_CRATES; do
    if [ "$crate" = "native-theme" ]; then
        run_check "docs ($crate)" \
            env -u CARGO_ENCODED_RUSTDOCFLAGS RUSTDOCFLAGS="-D warnings" cargo doc -p "$crate" --no-deps
        run_check "docs, private items ($crate, Linux features)" \
            env -u CARGO_ENCODED_RUSTDOCFLAGS RUSTDOCFLAGS="-D warnings" \
            cargo doc -p "$crate" --no-deps --document-private-items --features "$NT_FEATURES"
    else
        run_check "docs, private items ($crate)" \
            env -u CARGO_ENCODED_RUSTDOCFLAGS RUSTDOCFLAGS="-D warnings" cargo doc -p "$crate" --no-deps --document-private-items
    fi
done
# docs.rs builds native-theme-iced with every feature, and a doc item behind a
# feature gate can only break there. No other gate documents that configuration.
run_check "docs (native-theme-iced, all features)" \
    env -u CARGO_ENCODED_RUSTDOCFLAGS RUSTDOCFLAGS="-D warnings" cargo doc -p native-theme-iced --no-deps --all-features
# docs.rs builds native-theme-egui with every feature too (its
# `[package.metadata.docs.rs]` says `all-features = true`).
run_check "docs (native-theme-egui, all features)" \
    env -u CARGO_ENCODED_RUSTDOCFLAGS RUSTDOCFLAGS="-D warnings" cargo doc -p native-theme-egui --no-deps --all-features
run_check "docs (native-theme-egui-widgets, all features)" \
    env -u CARGO_ENCODED_RUSTDOCFLAGS RUSTDOCFLAGS="-D warnings" cargo doc -p native-theme-egui-widgets --no-deps --all-features

# ─────────────────────────────────────────────────────────────────────────────
# Section: archive index
#
# An implemented plan moves to docs/archive/ with its rationale and spec, and
# the plan's last task adds them to the index table in docs/archive/README.md
# (CONTRIBUTING.md, "Where decisions live"). This lists every docs/archive/*.md
# the index does not name. The index writes a set as `name-{rationale,spec,plan}.md`,
# so its brace sets are expanded first.
# ─────────────────────────────────────────────────────────────────────────────
print_section "Archive index"
run_check "archive index (docs/archive/README.md)" python3 -c '
import glob, os, re, sys

with open("docs/archive/README.md") as f:
    index = f.read()
named = set()
for token in re.findall(r"[\w.{},-]+\.md", index):
    names = [token]
    while any("{" in n for n in names):
        expanded = []
        for n in names:
            m = re.search(r"\{([^{}]*)\}", n)
            if m:
                expanded.extend(n[:m.start()] + alt + n[m.end():] for alt in m.group(1).split(","))
            else:
                expanded.append(n)
        names = expanded
    named.update(names)
missing = sorted(
    name for name in (os.path.basename(p) for p in glob.glob("docs/archive/*.md"))
    if name != "README.md" and name not in named
)
for name in missing:
    print(f"docs/archive/{name} is not named in docs/archive/README.md")
sys.exit(1 if missing else 0)
'

# ─────────────────────────────────────────────────────────────────────────────
# Section: docs.rs emulation
#
# docs.rs documents a crate only after it is published, so a docs.rs failure
# would otherwise first be seen after the tag, with the version already on
# crates.io. scripts/check_docsrs.py documents each crate the way docs.rs will:
# nightly rustdoc on the library, with the features and targets of its
# `[package.metadata.docs.rs]`, `DOCS_RS=1` and `--cfg docsrs`, plus
# `-D warnings`. The section above documents with the stable toolchain and the
# workspace's own features, which is not that configuration. A missing nightly
# toolchain or target fails the check rather than skipping it: a gate nobody
# runs is not a gate.
# ─────────────────────────────────────────────────────────────────────────────
print_section "docs.rs emulation"
if [[ $COMMIT_MODE ]]; then
    print_skipped "docs.rs emulation"
else
    for crate in $WORKSPACE_CRATES; do
        run_check "docs.rs ($crate)" python3 -I scripts/check_docsrs.py "$crate"
    done
fi

# ─────────────────────────────────────────────────────────────────────────────
# Section: packaging
#
# `cargo package` builds each tarball and compiles it as if it had been
# downloaded from crates.io. The workspace-internal dependency
# (native-theme) is passed in the same invocation so that
# compile resolves them from the freshly built tarballs rather than the
# registry; the version under test is therefore verifiable before it is
# published. `--allow-dirty` because this script runs on the working tree, not
# on a release commit. Publishing itself, in dependency order with index waits
# between crates, is done by .github/workflows/publish.yml on a `v*` tag.
# ─────────────────────────────────────────────────────────────────────────────
print_section "Packaging"
if [[ $COMMIT_MODE ]]; then
    print_skipped "Packaging"
else
    PKG_TARGET="target/package-verify"
    # The package steps' preparation, which changes files: not for a listing.
    if [[ ! $LIST_STEPS ]]; then
        # cargo unpacks each packaged workspace crate into a local-registry source
        # cache (a `-<hash>` directory under $CARGO_HOME/registry/src, beside crates.io's
        # `index.crates.io-…`) and reuses that copy while the version is unchanged, so a
        # connector would be compiled against the native-theme of an earlier run and a
        # stale API would pass or fail for the wrong reason. Those copies of this
        # version's workspace crates are removed first; cargo unpacks the current
        # tarballs again. crates.io's own cache is not touched.
        WS_VERSION=$(cargo pkgid -p native-theme | sed 's/.*[@#]//')
        find "${CARGO_HOME:-$HOME/.cargo}/registry/src" -mindepth 2 -maxdepth 2 -type d \
            -path "*/registry/src/-*/native-theme*-$WS_VERSION" -exec rm -rf {} +
        # The packages are verified in a target directory of their own, where only the
        # workspace crates are cleaned before each run: cargo reuses a registry-sourced
        # build of the same name and version without looking at its source, and the
        # dependencies stay built between runs. The workspace's own target/ is untouched.
        cargo clean --target-dir "$PKG_TARGET" \
            -p native-theme -p native-theme-build \
            -p native-theme-iced -p native-theme-gpui -p native-theme-egui -p native-theme-egui-widgets >/dev/null 2>&1 || true
    fi
    run_check "package (core: native-theme · build)" \
        cargo package -p native-theme -p native-theme-build --allow-dirty --target-dir "$PKG_TARGET"
    run_check "package (native-theme-iced)" \
        cargo package -p native-theme -p native-theme-iced --allow-dirty --target-dir "$PKG_TARGET"
    # The gpui connector is packaged apart, as crates.io builds it: in a
    # worktree of HEAD, without the workspace's gpui_platform_web patch and the
    # egui members (scripts/publish_gpui_alone.sh says why). It goes with the
    # copy in tools/vendored.
    run_check "package (native-theme-gpui, alone, at HEAD)" \
        scripts/publish_gpui_alone.sh --check
    if [[ ! $LIST_STEPS ]] && [ -n "$(git status --porcelain 2>/dev/null)" ]; then
        print_warn "uncommitted changes: the gpui connector's package was checked at HEAD"
    fi
    run_check "package (native-theme-egui)" \
        cargo package -p native-theme -p native-theme-egui --allow-dirty --target-dir "$PKG_TARGET"
    run_check "package (native-theme-egui-widgets)" \
        cargo package -p native-theme -p native-theme-egui -p native-theme-egui-widgets --allow-dirty --target-dir "$PKG_TARGET"
fi

# ─────────────────────────────────────────────────────────────────────────────
# Section: security & dependency freshness
#
# cargo audit checks Cargo.lock against the RustSec advisory database. Hard: a
# known advisory must not sit in the lock, and an audit that cannot run (the
# database fetch, a lockfile it cannot parse) checked nothing. .cargo/audit.toml
# denies the informational advisories too (unmaintained, unsound, yanked), and
# lets one pass only through an ignore entry that gives its reason.
#
# Both modes run it, as CI does on every push: an advisory published or a
# release yanked between two full runs fails the next commit, where it waited
# for the next full run (M9c CI1: RUSTSEC-2026-0386 and clipboard-win 5.4.1's
# yank reached CI after 71 per-commit runs had passed). `cargo audit` fetches
# the database on every run and updates the crates.io index for its yank
# check. Without a network the fetch fails ("couldn't fetch advisory
# database"); the full run then fails, and the per-commit subset audits the
# lock against the cached database (`--no-fetch`, which updates no index, so
# a new yank goes unseen) and warns, naming the cached database's date; with
# no cached database that loads ("error loading advisory database") it warns
# that the audit did not run. A release gate does not fail because a server
# is out of reach; CI audits every push.
# ─────────────────────────────────────────────────────────────────────────────
audit_offline() {
    # $1 = description; the online audit could not fetch the database.
    local start=$SECONDS
    local output
    local status=0
    set +e
    output=$(cargo audit --no-fetch 2>&1)
    status=$?
    set -e
    local elapsed
    elapsed=$(format_elapsed "$((SECONDS - start))")
    if [ "$status" -ne 0 ] && grep -q "error loading advisory database" <<<"$output"; then
        print_warn "$1: not run, offline and no cached advisory database loads" "$elapsed" "soft"
        return 0
    fi
    if [ "$status" -ne 0 ]; then
        printf "%s\n" "$output" >&2
        print_fail "$1, offline, cached database" "$elapsed"
        step_stop
        return 0
    fi
    local db dated
    db=$(sed -n 's/\x1b\[[0-9;]*m//g; s/.*security advisories (from \(.*\))$/\1/p' <<<"$output")
    dated=""
    if [ -n "$db" ] && [ -d "$db" ]; then
        dated=$(git -C "$db" log -1 --format=%cs 2>/dev/null || true)
    fi
    print_warn "$1: offline, the cached database of ${dated:-an unknown date}, no yank check" "$elapsed" "soft"
}

print_section "Security audit"
if ! step_planned "$AUDIT_STEP"; then
    run_check "$AUDIT_STEP" cargo audit
elif [[ ! $HAVE_AUDIT ]]; then
    printf "${DIM}   not run: cargo-audit is not installed (failed above)${NC}\n"
elif [[ $COMMIT_MODE ]]; then
    audit_start=$SECONDS
    set +e
    audit_output=$(cargo audit 2>&1)
    audit_status=$?
    set -e
    if [ "$audit_status" -eq 0 ]; then
        print_ok "$AUDIT_STEP" "$(format_elapsed "$((SECONDS - audit_start))")"
    elif grep -q "couldn't fetch advisory database" <<<"$audit_output"; then
        audit_offline "$AUDIT_STEP"
    else
        printf "%s\n" "$audit_output" >&2
        print_fail "$AUDIT_STEP" "$(format_elapsed "$((SECONDS - audit_start))")"
        printf "${RED}   Failed command:${NC} cargo audit\n" >&2
        step_stop
    fi
else
    run_check "$AUDIT_STEP" cargo audit
fi

print_section "Outdated dependencies"
if [[ $COMMIT_MODE ]]; then
    print_skipped "Outdated dependencies"
elif ! step_wanted "$OUTDATED_STEP" cargo outdated; then
    :
elif [[ ! $HAVE_OUTDATED ]]; then
    printf "${DIM}   not run: cargo-outdated is not installed (failed above)${NC}\n"
else
    set +e
    # --depth 1 restricts to direct workspace dependencies; without it, cargo
    # outdated walks transitive deps and reports confusing duplicate-version
    # artifacts (e.g. "Latest 0.12.3" for hashbrown 0.17.0) from unrelated
    # subgraphs.
    #
    # --exclude zbus: cargo outdated resolves every dependency at its newest
    # release, and zbus 6 has no `blocking-api` feature, which native-theme's
    # `watch` enables on zbus 5, so the run failed on zbus and listed nothing
    # (2026-10-17 to 2026-11-14). zbus stays at 5 for the reasons in
    # docs/todo.md ("Dependencies: zbus 6 ..."); the line printed below keeps
    # the exclusion visible. Remove both with the move to zbus 6.
    #
    # --exclude gpui (official GPUI): gpui-kit, gpui-base and gpui-component
    # 1.0.0 each require gpui `=0.3.0` (their Cargo.toml), so raising the
    # connector's requirement to a newer gpui, as cargo outdated does, has no
    # resolution, and the run failed and listed nothing (then gpui-pre 0.3.13,
    # 2026-11-19). gpui moves with GPUI Kit, whose own row is compared; remove
    # both when GPUI Kit stops pinning gpui exactly.
    #
    # A copy of HEAD, in which Cargo.toml's [patch] names the vendored crates
    # by absolute paths: cargo outdated resolves in a temporary folder that
    # holds the members and no patched crate, so a relative path failed the
    # run, which listed nothing (2026-12-30).
    OUTDATED_DIR=$(mktemp -d)
    git archive HEAD | tar -x -C "$OUTDATED_DIR" \
        && sed -i.orig "s|path = \"tools/vendored/|path = \"$PWD/tools/vendored/|" "$OUTDATED_DIR/Cargo.toml"
    OUTDATED_OUT=$(cd "$OUTDATED_DIR" && cargo outdated --workspace --depth 1 --exclude zbus,gpui 2>&1)
    OUTDATED_STATUS=$?
    rm -rf "${OUTDATED_DIR:?}"
    set -e
    printf "${DIM}   zbus is not compared: it stays at 5, see docs/todo.md (Dependencies: zbus 6)${NC}\n"
    printf "${DIM}   gpui is not compared: GPUI Kit 1.0.0 requires it at =0.3.0${NC}\n"
    # A row is outdated when Latest ($4) is a version other than Project ($2).
    # Compat ($3) is `---` when every newer release is semver-incompatible, as
    # each 0.x minor bump is, so it is not the column to read. `--workspace`
    # lists a dependency under every member that has it, so each name and
    # version is listed once. The count is the list's, so the two cannot
    # disagree.
    OUTDATED_ROWS=$(printf "%s\n" "$OUTDATED_OUT" \
        | awk '$1 ~ /^[a-z]/ && $2 ~ /^[0-9]/ && $4 ~ /^[0-9]/ && $2 != $4 && !seen[$1 " " $2]++ {printf "   %s %s -> %s\n", $1, $2, $4}' \
        | sort)
    OUTDATED_COUNT=$(printf "%s\n" "$OUTDATED_ROWS" | awk 'NF {c++} END {print c+0}')
    if [ "$OUTDATED_STATUS" -ne 0 ]; then
        # A failed run lists no rows, so its count says nothing.
        print_warn "cargo outdated failed (exit $OUTDATED_STATUS): dependencies not checked"
        printf "${DIM}%s${NC}\n" "$(printf '%s\n' "$OUTDATED_OUT" | grep -v '^[[:space:]]*$' | tail -5)"
    elif [ "$OUTDATED_COUNT" -eq 0 ]; then
        print_ok "All dependencies current"
    else
        print_warn "$OUTDATED_COUNT outdated dependency/dependencies"
        # The rows the count counts, instead of the first lines of the
        # per-member tables, which showed only the first member's.
        printf "${DIM}%s${NC}\n" "$OUTDATED_ROWS"
    fi
fi

# ─────────────────────────────────────────────────────────────────────────────
# Section: visual assets
#
# scripts/generate_assets_release.sh captures the screenshots and GIFs and stamps
# docs/assets/PROVENANCE.toml with a hash over the sources they came from
# (scripts/update_provenance.sh). A mismatch at HEAD is a warning while the
# CHANGELOG entry for this version still says "Unreleased" and a hard failure
# once it carries a date: the release commit exists, so this tree is about to
# be tagged. The crates.io workflow's release gate runs the same check on the tag.
# ─────────────────────────────────────────────────────────────────────────────
print_section "Visual assets"
if [[ $COMMIT_MODE ]]; then
    print_skipped "Visual assets"
elif step_wanted "visual assets" bash scripts/update_provenance.sh check; then
    set +e
    STAMP_MSG=$(bash scripts/update_provenance.sh check 2>&1)
    STAMP_STATUS=$?
    CLEAN_MSG=$(bash scripts/update_provenance.sh verify-clean 2>&1)
    CLEAN_STATUS=$?
    set -e
    if [ "$STAMP_STATUS" -eq 0 ]; then
        print_ok "$STAMP_MSG"
    elif grep -qE "^## \[${CURRENT_VERSION//./\\.}\] - [0-9]{4}-[0-9]{2}-[0-9]{2}" CHANGELOG.md; then
        print_fail "$STAMP_MSG"
        printf "${DIM}    CHANGELOG.md dates %s: release tree, regenerate the assets before tagging${NC}\n" "$CURRENT_VERSION"
    else
        print_warn "$STAMP_MSG"
    fi
    if [ "$CLEAN_STATUS" -ne 0 ]; then
        print_warn "asset sources have uncommitted changes; the stamp check compared HEAD"
        printf "${DIM}%s${NC}\n" "$(printf '%s\n' "$CLEAN_MSG" | tail -n +2 | head -5)"
    fi
fi

# ─────────────────────────────────────────────────────────────────────────────
# Section: compatibility claims
#
# Each connector's README states the upstream set it has been verified
# against. scripts/update_compatibility.sh run earns that line — it resolves the
# newest upstream release on a throwaway lockfile, runs the connector's gates
# on it and stamps docs/COMPATIBILITY.toml — and `check` says here whether the
# connector's sources are still the ones that run covered. Same class as the
# asset stamp above: a warning while the CHANGELOG entry for this version
# still says "Unreleased" and a hard failure once it carries a date, because a
# release must not state a compatibility nobody verified. `check` reads git
# and the stamp, never the registry.
# ─────────────────────────────────────────────────────────────────────────────
print_section "Compatibility claims"
if [[ $COMMIT_MODE ]]; then
    print_skipped "Compatibility claims"
elif step_wanted "compatibility claims" bash scripts/update_compatibility.sh check; then
    set +e
    COMPAT_MSG=$(bash scripts/update_compatibility.sh check 2>&1)
    COMPAT_STATUS=$?
    set -e
    if [ "$COMPAT_STATUS" -eq 0 ]; then
        print_ok "$COMPAT_MSG"
    elif grep -qE "^## \[${CURRENT_VERSION//./\\.}\] - [0-9]{4}-[0-9]{2}-[0-9]{2}" CHANGELOG.md; then
        print_fail "$COMPAT_MSG"
        printf "${DIM}    CHANGELOG.md dates %s: release tree, re-verify before tagging${NC}\n" "$CURRENT_VERSION"
    else
        print_warn "$COMPAT_MSG"
    fi
fi

[[ ! $LIST_STEPS ]] || exit 0

if [[ $BESIDE_CI ]]; then
    # A step a condition kept from this host (its system, a missing target) is
    # checked nowhere, as CI does not run it either.
    while IFS= read -r step; do
        if [[ -z "${STEPS_MADE[$step]+set}" ]]; then
            print_fail "$step: not made, and CI does not run it"
        fi
    done <<<"$LOCAL_STEP_NAMES"
    # The steps read the working tree, so it is held to the same commit to
    # the end.
    if ! END_COMMIT=$(pushed_commit); then
        print_fail "the commit checked, at the end of the run: $END_COMMIT"
    elif [ "$END_COMMIT" != "$BESIDE_CI_COMMIT" ]; then
        print_fail "HEAD moved from ${BESIDE_CI_COMMIT:0:9} to ${END_COMMIT:0:9} during the run"
    fi
    if [ "$FAIL_COUNT" -eq 0 ] \
        && ! { mkdir -p target && printf "%s\n" "$BESIDE_CI_COMMIT" >"$BESIDE_CI_RECORD"; }; then
        print_fail "$BESIDE_CI_RECORD could not be written"
    fi
fi

# ─────────────────────────────────────────────────────────────────────────────
# Final summary
# ─────────────────────────────────────────────────────────────────────────────
# The skipped steps of both sets count as checks, not as passes.
TOTAL=$((PASS_COUNT + WARN_COUNT + FAIL_COUNT + ${#CACHED[@]} + ${#QUICK_UNCHANGED[@]}))
ELAPSED_TOTAL=$(format_elapsed "$((SECONDS - SCRIPT_START))")
# The count of unchanged steps where a cache was on, and of the steps left to
# CI with --beside-ci; the full run's line stays as it was.
UNCHANGED_COUNT=""
if [[ $BESIDE_CI ]]; then
    UNCHANGED_COUNT=" · ${#CI_STEPS[@]} more are CI's"
fi
if [[ $STEP_CACHE ]]; then
    UNCHANGED_COUNT=" · $((${#CACHED[@]} + ${#QUICK_UNCHANGED[@]})) unchanged"
fi

printf "\n${BOLD}═══════════════════════════════════════════════════════════════════${NC}\n"

if [[ $BESIDE_CI ]]; then
    if [ "$FAIL_COUNT" -ne 0 ]; then
        printf "${BOLD}${RED}${ICON_FAIL} FAILED${NC} · native-theme v%s, the checks CI does not run\n" "$CURRENT_VERSION"
    elif [ "$WARN_COUNT" -eq 0 ]; then
        printf "${BOLD}${GREEN}${ICON_PARTY} ALL PASS${NC} · native-theme v%s, the checks CI does not run\n" "$CURRENT_VERSION"
    else
        printf "${BOLD}${GREEN}${ICON_PARTY} PASS WITH WARNINGS${NC} · native-theme v%s, the checks CI does not run\n" "$CURRENT_VERSION"
    fi
elif [[ $QUICK_MODE ]]; then
    if [ "$FAIL_COUNT" -ne 0 ]; then
        printf "${BOLD}${RED}${ICON_FAIL} FAILED${NC} · native-theme v%s per-task gate\n" "$CURRENT_VERSION"
    elif [ "$WARN_COUNT" -eq 0 ]; then
        printf "${BOLD}${GREEN}${ICON_PARTY} ALL PASS${NC} · native-theme v%s per-task gate (not a per-commit or release check)\n" "$CURRENT_VERSION"
    else
        printf "${BOLD}${GREEN}${ICON_PARTY} PASS WITH WARNINGS${NC} · native-theme v%s per-task gate (not a per-commit or release check)\n" "$CURRENT_VERSION"
    fi
elif [[ $COMMIT_MODE ]]; then
    if [ "$FAIL_COUNT" -ne 0 ]; then
        printf "${BOLD}${RED}${ICON_FAIL} FAILED${NC} · native-theme v%s per-commit subset\n" "$CURRENT_VERSION"
    elif [ "$WARN_COUNT" -eq 0 ]; then
        printf "${BOLD}${GREEN}${ICON_PARTY} ALL PASS${NC} · native-theme v%s per-commit subset (not a release check)\n" "$CURRENT_VERSION"
    else
        printf "${BOLD}${GREEN}${ICON_PARTY} PASS WITH WARNINGS${NC} · native-theme v%s per-commit subset (not a release check)\n" "$CURRENT_VERSION"
    fi
elif [ "$FAIL_COUNT" -eq 0 ]; then
    if [ "$WARN_COUNT" -eq 0 ]; then
        printf "${BOLD}${GREEN}${ICON_PARTY} ALL PASS${NC} · native-theme v%s ready for release\n" "$CURRENT_VERSION"
    else
        printf "${BOLD}${GREEN}${ICON_PARTY} PASS WITH WARNINGS${NC} · native-theme v%s ready for release\n" "$CURRENT_VERSION"
    fi
else
    printf "${BOLD}${RED}${ICON_FAIL} FAILED${NC} · native-theme v%s NOT ready for release\n" "$CURRENT_VERSION"
fi

printf "   ${DIM}%d checks · ${GREEN}%d %s${NC}${DIM} · ${YELLOW}%d %s${NC}${DIM} · ${RED}%d %s${NC}${DIM}%s · %s total${NC}\n" \
    "$TOTAL" "$PASS_COUNT" "$ICON_OK" "$WARN_COUNT" "$ICON_WARN" "$FAIL_COUNT" "$ICON_FAIL" "$UNCHANGED_COUNT" "$ELAPSED_TOTAL"

if [ "$WARN_COUNT" -gt 0 ]; then
    printf "\n${BOLD}${YELLOW}Warnings (re-summarised):${NC}\n"
    for w in ${WARNINGS[@]+"${WARNINGS[@]}"}; do
        printf "   ${YELLOW}${ICON_WARN}${NC} %s\n" "$w"
    done
fi

if [ "$FAIL_COUNT" -gt 0 ]; then
    printf "\n${BOLD}${RED}Failures (re-summarised):${NC}\n"
    for f in ${FAILURES[@]+"${FAILURES[@]}"}; do
        printf "   ${RED}${ICON_FAIL}${NC} %s\n" "$f"
    done
fi

print_cached
print_quick_unchanged

if [[ $COMMIT_MODE ]]; then
    printf "\n${BOLD}Skipped (%s mode):${NC}\n" "$MODE_FLAG"
    for s in ${SKIPPED[@]+"${SKIPPED[@]}"}; do
        printf "   ${DIM}%s${NC}\n" "$s"
    done
fi

printf "${BOLD}═══════════════════════════════════════════════════════════════════${NC}\n"

if [[ $BESIDE_CI ]]; then
    if [ "$FAIL_COUNT" -eq 0 ]; then
        printf "\n   CI's own steps are not run here: this and a green CI run on the same commit\n"
        printf "   (${DIM}gh run list --commit %s${NC}) are the release's check.\n\n" "$BESIDE_CI_COMMIT"
        exit 0
    fi
    exit 1
elif [[ $QUICK_MODE ]]; then
    if [ "$FAIL_COUNT" -eq 0 ]; then
        printf "\n   ${DIM}./scripts/check_release.sh --commit${NC} runs every third code task (unit), counted from\n"
        printf "   the last --commit, on a release's last code task, after a lock or toolchain change and\n"
        printf "   where a plan names a task structural; --quick at a task's end.\n\n"
        exit 0
    fi
    exit 1
elif [[ $COMMIT_MODE ]]; then
    if [ "$FAIL_COUNT" -eq 0 ]; then
        printf "\n   Before a release, CI and ${DIM}./scripts/check_release.sh --beside-ci${NC}, started together\n"
        printf "   on the pushed commit, check the rest.\n\n"
        exit 0
    fi
    exit 1
elif [ "$FAIL_COUNT" -eq 0 ]; then
    printf "\n${BOLD}${BLUE}Next steps:${NC}\n"
    printf "   1. Review the changes once more\n"
    printf "   2. Visual assets and compatibility: if either check above warned, push, so that CI starts,\n"
    printf "      run ${DIM}./scripts/update_compatibility.sh run --stale${NC} beside it, then\n"
    printf "      ${DIM}./scripts/generate_assets_release.sh${NC}, and commit the assets with docs/assets/PROVENANCE.toml,\n"
    printf "      docs/COMPATIBILITY.toml and the connector READMEs they rewrote\n"
    printf "   3. Date the CHANGELOG entry, set its compare link, commit ${DIM}chore(release): v%s${NC}\n" "$CURRENT_VERSION"
    printf "   4. Push the release branch; CI runs on that commit\n"
    printf "   5. Beside it, ${DIM}./scripts/check_release.sh --beside-ci${NC} on that commit (both stamp checks\n"
    printf "      are hard once the entry is dated); what CI runs is not run here again\n"
    printf "   6. ${DIM}./scripts/publish_release.sh --title … --notes <file> --dry-run${NC}, then without\n"
    printf "      --dry-run: it fast-forwards main, pushes the tag v%s (publish.yml's release gate\n" "$CURRENT_VERSION"
    printf "      re-checks the tag name and both stamps, then CI runs on the tag's commit, every\n"
    printf "      crate is packaged and documented as docs.rs will, and only then are they published\n"
    printf "      in dependency order), creates the GitHub release and waits for docs.rs\n"
    printf "   7. Manual fallback for the uploads, same order:\n"
    printf "      ${DIM}cargo publish -p native-theme${NC}\n"
    printf "      ${DIM}cargo publish -p native-theme-build${NC}\n"
    printf "      ${DIM}cargo publish -p native-theme-iced${NC}\n"
    printf "      ${DIM}cargo publish -p native-theme-egui${NC}\n"
    printf "      ${DIM}cargo publish -p native-theme-egui-widgets${NC}\n"
    printf "      ${DIM}scripts/publish_gpui_alone.sh v%s${NC}  (the gpui connector, without the workspace's patch)\n" "$CURRENT_VERSION"
    echo
    exit 0
else
    exit 1
fi
