#!/usr/bin/env bash
# A `cargo check` at a crate's rust-version that Cargo may refuse for a
# dependency the workspace's lock forces above that version.
#
#   scripts/check_msrv_floor.sh [+<toolchain>] <cargo check arguments…>
#   scripts/check_msrv_floor.sh --self-test
#
# One lock holds one version of a package. Where another crate of the
# workspace forces a dependency to a release whose rust-version is above the
# checked crates', Cargo refuses the check before it compiles anything,
# although an application without that other crate resolves an older release
# the checked crates accept. The packages this is known for are listed below,
# each with its reason (EXCEPTIONS).
#
# Step 1 runs `cargo [+toolchain] check <arguments>` as given. Where it
# passes, the list must be empty: an entry Cargo no longer needs is named as
# stale and fails the run. Where Cargo refuses it, the refused packages must
# be exactly the listed ones: an unlisted package fails, and so does a listed
# one Cargo did not refuse (stale). Any other failure of step 1 is passed
# through with Cargo's output. Step 2, only after an exact match, runs the
# same command with `--ignore-rust-version` and exits with its status; on
# success it prints each exception it applied. The script names the step
# that failed.
#
# `--self-test` runs the parsing and the decision on canned Cargo outputs
# (the refusal measured on 2026-12-01, a two-package refusal, an unrelated
# compile error, an empty output) and runs no cargo.
#
# CI's msrv job (.github/workflows/ci.yml) runs it for its first check at the
# workspace's rust-version, as does scripts/msrv_checks.sh (through
# scripts/check_release.sh); CI's parity job runs the self-test.
set -euo pipefail

# Every excepted package, "<name>|<reason>".
EXCEPTIONS=(
    "notify-types|forced to 2.3.x in the workspace's lock by gpui-component's notify 9; native-theme's notify 8.2 accepts 2.2.0 (rust-version 1.88), which Cargo's version-aware resolver takes on Rust 1.88 and which an application on the older resolver pins"
)

# The parsing reads Cargo's lines from their first character, and CI sets
# CARGO_TERM_COLOR=always.
export CARGO_TERM_COLOR=never

# The listed names, one per line, sorted.
exception_names() {
    local entry
    for entry in ${EXCEPTIONS[@]+"${EXCEPTIONS[@]}"}; do
        printf "%s\n" "${entry%%|*}"
    done | sort -u
}

# The reason listed for the package $1.
exception_reason() {
    local entry
    for entry in ${EXCEPTIONS[@]+"${EXCEPTIONS[@]}"}; do
        if [ "${entry%%|*}" = "$1" ]; then
            printf "%s\n" "${entry#*|}"
            return 0
        fi
    done
}

# Cargo's refusal in the output $1: the names of the refused packages, one per
# line, sorted. Returns 1, printing nothing, where $1 holds no refusal: a line
# `error: rustc <version> is not supported by the following package:` (or
# `packages:`) followed by one line `  <name>@<version> requires rustc
# <version>` per package.
refused_names() {
    local line in_list=0
    local -a names=()
    while IFS= read -r line || [ -n "$line" ]; do
        if [[ $line =~ ^error:\ rustc\ [^[:space:]]+\ is\ not\ supported\ by\ the\ following\ packages?:$ ]]; then
            in_list=1
            continue
        fi
        if [ "$in_list" -eq 1 ]; then
            if [[ $line =~ ^\ \ ([^[:space:]@]+)@[^[:space:]]+\ requires\ rustc\ [^[:space:]]+$ ]]; then
                names+=("${BASH_REMATCH[1]}")
                continue
            fi
            in_list=2
        fi
    done <<<"$1"
    if [ "${#names[@]}" -eq 0 ]; then
        return 1
    fi
    printf "%s\n" "${names[@]}" | sort -u
}

# The decision on step 1's exit status $1 and output $2, against the listed
# names $3 (one per line): prints "pass", "retry" or "passthrough" on its
# first line, then one finding per line, and returns 0; "fail" with its
# findings where the list does not match.
decide() {
    local status="$1" output="$2" listed="$3"
    local refused name
    local -a findings=()
    if [ "$status" -eq 0 ]; then
        while IFS= read -r name; do
            [ -n "$name" ] && findings+=("stale: Cargo refused nothing, $name is listed")
        done <<<"$listed"
        if [ "${#findings[@]}" -eq 0 ]; then
            printf "pass\n"
        else
            printf "fail\n"
            printf "%s\n" "${findings[@]}"
        fi
        return 0
    fi
    if ! refused=$(refused_names "$output"); then
        printf "passthrough\n"
        return 0
    fi
    while IFS= read -r name; do
        if [ -n "$name" ] && ! grep -qxF -- "$name" <<<"$listed"; then
            findings+=("unlisted: Cargo refused $name, which is not listed")
        fi
    done <<<"$refused"
    while IFS= read -r name; do
        if [ -n "$name" ] && ! grep -qxF -- "$name" <<<"$refused"; then
            findings+=("stale: $name is listed, Cargo did not refuse it")
        fi
    done <<<"$listed"
    if [ "${#findings[@]}" -eq 0 ]; then
        printf "retry\n"
    else
        printf "fail\n"
        printf "%s\n" "${findings[@]}"
    fi
}

self_test() {
    local failed=0
    # $1 = case, $2 = status, $3 = output, $4 = listed names, $5 = expected decision
    expect() {
        local got
        got=$(decide "$2" "$3" "$4")
        if [ "$got" = "$5" ]; then
            printf "ok    %s\n" "$1"
        else
            printf "FAIL  %s\n        expected: %s\n        got:      %s\n" "$1" \
                "$(tr '\n' '/' <<<"$5")" "$(tr '\n' '/' <<<"$got")"
            failed=1
        fi
    }
    # The refusal measured on 2026-12-01: the msrv job's first check on Rust
    # 1.88.0 against the lock gpui-component 0.12.0 forces.
    local measured
    measured=$(
        cat <<'EOF'
error: rustc 1.88.0 is not supported by the following package:
  notify-types@2.3.1 requires rustc 1.91
Either upgrade rustc or select compatible dependency versions with
`cargo update <name>@<current-ver> --precise <compatible-ver>`
where `<compatible-ver>` is the latest version supporting rustc 1.88.0

EOF
    )
    # A synthetic second package beside it, as Cargo words a refusal of two.
    local two
    two=$(
        cat <<'EOF'
error: rustc 1.88.0 is not supported by the following packages:
  notify-types@2.3.1 requires rustc 1.91
  other-crate@1.0.0 requires rustc 1.90
Either upgrade rustc or select compatible dependency versions with
`cargo update <name>@<current-ver> --precise <compatible-ver>`
where `<compatible-ver>` is the latest version supporting rustc 1.88.0

EOF
    )
    # A synthetic compile error, in Cargo's form.
    local compile_error
    compile_error=$(
        cat <<'EOF'
    Checking native-theme v0.8.0 (/work/native-theme)
error[E0308]: mismatched types
 --> native-theme/src/lib.rs:1:14
  |
1 | const X: u8 = "";
  |               ^^ expected `u8`, found `&str`

error: could not compile `native-theme` (lib) due to 1 previous error
EOF
    )
    local listed
    listed=$(exception_names)

    if [ "$listed" != "notify-types" ]; then
        printf "FAIL  the list is notify-types alone: it is '%s'\n" "$(tr '\n' ' ' <<<"$listed")"
        failed=1
    else
        printf "ok    the list is notify-types alone\n"
    fi
    expect "the measured refusal matches the list" 101 "$measured" "notify-types" "retry"
    expect "the measured refusal against an empty list" 101 "$measured" "" \
        "$(printf 'fail\nunlisted: Cargo refused notify-types, which is not listed')"
    expect "the measured refusal against a longer list" 101 "$measured" "$(printf 'notify-types\nother-crate')" \
        "$(printf 'fail\nstale: other-crate is listed, Cargo did not refuse it')"
    expect "a two-package refusal matches both listed" 101 "$two" "$(printf 'notify-types\nother-crate')" "retry"
    expect "a two-package refusal against one listed" 101 "$two" "notify-types" \
        "$(printf 'fail\nunlisted: Cargo refused other-crate, which is not listed')"
    expect "an unrelated compile error passes through" 101 "$compile_error" "notify-types" "passthrough"
    expect "an empty output passes through" 101 "" "notify-types" "passthrough"
    expect "a passing check with nothing listed passes" 0 "" "" "pass"
    expect "a passing check with an entry listed fails it as stale" 0 "" "notify-types" \
        "$(printf 'fail\nstale: Cargo refused nothing, notify-types is listed')"

    echo
    if [ "$failed" -eq 0 ]; then
        echo "check_msrv_floor.sh: the self-test passes."
        return 0
    fi
    echo "check_msrv_floor.sh: the self-test fails."
    return 1
}

if [ "${1-}" = "--self-test" ]; then
    if [ "$#" -ne 1 ]; then
        echo "check_msrv_floor.sh: --self-test takes no other argument" >&2
        exit 2
    fi
    self_test
    exit $?
fi

toolchain=()
if [[ ${1-} == +* ]]; then
    toolchain=("$1")
    shift
fi
if [ "$#" -eq 0 ]; then
    echo "usage: scripts/check_msrv_floor.sh [+<toolchain>] <cargo check arguments…> | --self-test" >&2
    exit 2
fi

status=0
output=$(cargo ${toolchain[@]+"${toolchain[@]}"} check "$@" 2>&1) || status=$?
decision=$(decide "$status" "$output" "$(exception_names)")
verdict=$(head -n1 <<<"$decision")
case "$verdict" in
    pass)
        printf "%s\n" "$output"
        echo "check_msrv_floor.sh: step 1 (cargo check) passes; nothing is excepted."
        exit 0
        ;;
    passthrough)
        printf "%s\n" "$output"
        echo "check_msrv_floor.sh: step 1 (cargo check) fails (status $status), not on a rust-version refusal." >&2
        exit "$status"
        ;;
    fail)
        printf "%s\n" "$output"
        echo "check_msrv_floor.sh: step 1 (cargo check, status $status): Cargo's refusals are not the list's:" >&2
        tail -n +2 <<<"$decision" | sed 's/^/  /' >&2
        exit 1
        ;;
    retry) ;;
    *)
        echo "check_msrv_floor.sh: step 1: no decision read ('$verdict')" >&2
        exit 1
        ;;
esac

printf "%s\n" "$output"
echo "check_msrv_floor.sh: step 1 refused exactly the listed packages; step 2 runs with --ignore-rust-version."
status=0
cargo ${toolchain[@]+"${toolchain[@]}"} check "$@" --ignore-rust-version || status=$?
if [ "$status" -ne 0 ]; then
    echo "check_msrv_floor.sh: step 2 (cargo check --ignore-rust-version) fails (status $status)." >&2
    exit "$status"
fi
echo "check_msrv_floor.sh: step 2 passes, with these exceptions applied:"
while IFS= read -r name; do
    [ -n "$name" ] && printf "  %s: %s\n" "$name" "$(exception_reason "$name")"
done <<<"$(exception_names)"
exit 0
