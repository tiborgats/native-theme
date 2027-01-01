#!/usr/bin/env python3
"""Check that every step of check_release.sh runs somewhere before a release:
in CI, or in check_release.sh --beside-ci.

Run from anywhere in the repository:

    python3 -I scripts/check_ci_split.py
    python3 -I scripts/check_ci_split.py --local-steps
    python3 -I scripts/check_ci_split.py --self-test

`--local-steps` prints the descriptions of the steps CI does not run, one a
line, after the same checks: check_release.sh --beside-ci runs exactly those.
`--self-test` runs the reading and the comparison on synthetic workflows,
tables and step lists.

A step is a line of `check_release.sh --list-steps` (its description, a tab
and its command). It is CI's where

  * ci.yml runs the same command on its Linux runner, read from the file
    itself: every `run:` line of every job, for each entry of its matrix whose
    `if:` holds, `for` loops over literal words unrolled. Two commands are the
    same where program, subcommand, arguments and toolchain are, whatever the
    order of the options and of the features; the toolchain is the one the
    job's last `dtolnay/rust-toolchain` step before the command sets up, and a
    step's is stable. A step that denies warnings needs a CI command
    that does (`-- -D warnings`, or RUSTFLAGS or RUSTDOCFLAGS in the command or
    in the workflow's, job's or step's `env:`). A CI command under NT_NO_GPU=1 skips the
    tests that need a GPU adapter, so it is the same only as a step in CI's
    runner environment (scripts/run_in_runner_env.sh), which sets it too; or
  * a `[[covered]]` entry of scripts/ci_split.toml names it, with the CI
    commands that do its work in another form, each of which ci.yml must run,
    and, where CI leaves part of it out, the steps that do the rest (`rest`),
    each one of --beside-ci's. With a `rest` it may also name a step whose
    command ci.yml runs as it stands, where the tests find less on the runner.

Every other step must be named by a `[[local]]` entry, with the reason CI does
not run it: --beside-ci runs it. So a step added to check_release.sh, or a
command changed or removed in ci.yml, fails here until one of the two runs it,
and a table entry for a step that no longer exists, or, without a `rest`, for
one CI runs itself, is stale and fails too.

A step that denies warnings through RUSTFLAGS or RUSTDOCFLAGS must unset
CARGO_ENCODED_RUSTFLAGS or CARGO_ENCODED_RUSTDOCFLAGS (`env -u`), which Cargo
reads in the other's place: where the caller's environment had it, the step
would pass its warnings.

ci.yml is read by a reader of the shapes it uses, not by a YAML library
(Python has none of its own); a line or an expression of another shape is an
error, never skipped. Nor is there a reader of shell: a `run:` line is a plain
command of cargo, python3 or scripts/, a `for` over literal words, or one of
OTHER_LINES, which cannot keep another from running or hide its failure.
Anything else (`if`, `exit`, a function, a heredoc, `set`, a pipe) is an error,
and so are a step's `shell:` other than `bash` (without it a Windows runner's
step goes through PowerShell), an environment variable that is not one of
KNOWN_VARIABLES, an action that is not one of ACTIONS, and a workflow that does
not run on every push to main and every pull request.

Exits 0 when every step is in one of the two, 1 with each problem listed, 2
when an input cannot be read. Requires Python 3.11 (`tomllib`), and for
--list-steps bash, jq and cargo.
"""

import argparse
import re
import shlex
import subprocess
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CI = ".github/workflows/ci.yml"
TABLE = "scripts/ci_split.toml"


class Failure(Exception):
    """An input of a shape this script does not read."""


# ── GitHub's expressions, as ci.yml uses them ───────────────────────────────

EXPRESSION_TOKEN = re.compile(r"\s*(&&|\|\||==|!=|!|\(|\)|'(?:[^']|'')*'|[A-Za-z_][\w.-]*)")


def evaluate(expression, names):
    """The value of a GitHub expression: names (a dictionary), 'strings', `==`,
    `!=`, `!`, `&&`, `||`, parentheses, and the status functions, read as in a
    run where nothing failed."""
    tokens, at = [], 0
    text = expression.strip()
    while at < len(text):
        m = EXPRESSION_TOKEN.match(text, at)
        if m is None:
            raise Failure(f"expression not read: {expression!r}")
        tokens.append(m.group(1))
        at = m.end()
    tokens.append(None)
    position = 0

    def take(wanted=None):
        nonlocal position
        token = tokens[position]
        if wanted is not None and token != wanted:
            raise Failure(f"expression not read: {expression!r}")
        position += 1
        return token

    def primary():
        token = take()
        if token == "!":
            return not primary()
        if token == "(":
            value = either()
            take(")")
            return value
        if token is None or token in ("&&", "||", "==", "!=", ")"):
            raise Failure(f"expression not read: {expression!r}")
        if token.startswith("'"):
            return token[1:-1].replace("''", "'")
        if tokens[position] == "(":
            take("(")
            take(")")
            functions = {"success": True, "always": True, "failure": False, "cancelled": False}
            if token not in functions:
                raise Failure(f"expression not read: {expression!r}")
            return functions[token]
        if token.startswith("matrix."):
            return names.get(token, "")
        if token not in names:
            raise Failure(f"expression not read: {expression!r}")
        return names[token]

    def compared():
        value = primary()
        if tokens[position] in ("==", "!="):
            same = take() == "=="
            return (value == primary()) == same
        return value

    def both():
        value = compared()
        while tokens[position] == "&&":
            take()
            right = compared()
            value = right if value else value
        return value

    def either():
        value = both()
        while tokens[position] == "||":
            take()
            right = both()
            value = value if value else right
        return value

    value = either()
    take(None)
    if position != len(tokens):
        raise Failure(f"expression not read: {expression!r}")
    return value


def fill(text, names):
    """`text` with each `${{ expression }}` replaced by its value."""
    return re.sub(r"\$\{\{(.*?)\}\}", lambda m: str(evaluate(m.group(1), names)), text)


# ── ci.yml ──────────────────────────────────────────────────────────────────

# The variables its `env:` may set and a command may state: the colour changes
# nothing, the others `canonical` reads.
KNOWN_VARIABLES = {"CARGO_TERM_COLOR", "RUSTFLAGS", "RUSTDOCFLAGS", "NT_NO_GPU"}

# The actions its steps may use, and what their `with:` may hold.
TOOLCHAIN_ACTION = "dtolnay/rust-toolchain"
ACTIONS = {
    "actions/checkout": set(),
    "Swatinem/rust-cache": set(),
    TOOLCHAIN_ACTION: {"components", "targets"},
}

# A compared command: words alone, no quote, expansion or operator.
PLAIN_COMMAND = re.compile(r"(?:cargo|python3|(?:bash )?scripts/[\w./-]+)(?: [\w./,:=+-]+)*")

# The other lines a `run:` block may hold.
OTHER_LINES = re.compile(
    r"rustup target add [\w -]+"
    r"|sudo apt-get update && sudo apt-get install -y [\w .-]+"
    r"|git fetch --no-tags --depth=1 origin tag v[\d.]+"
)


def scalar(text):
    text = text.strip()
    if text.startswith('"') or text.startswith("'"):
        m = re.fullmatch(r"(\"[^\"]*\"|'[^']*')\s*(?:#.*)?", text)
        if m is None:
            raise Failure(f"{CI}: value not read: {text!r}")
        return m.group(1)[1:-1]
    return re.sub(r"\s+#.*$", "", text)


def flow(text, opening, closing):
    """The entries of a one-line `{ … }` or `[ … ]`, split at its commas."""
    text = scalar(text)
    if not (text.startswith(opening) and text.endswith(closing)):
        raise Failure(f"{CI}: value not read: {text!r}")
    return [
        part.strip() for part in re.findall(r"(?:\"[^\"]*\"|'[^']*'|[^,\"'])+", text[1:-1])
        if part.strip()
    ]


def blocks(lines, indent):
    """The `key: value` entries at `indent` of `lines`, in order: (key, the
    value on its own line, the lines below it). Comments and blank lines
    between them are left out; any other line is an error."""
    found = []
    for line in lines:
        stripped = line.strip()
        deeper = len(line) - len(line.lstrip(" "))
        if found and (not stripped or deeper > indent):
            found[-1][2].append(line)
        elif not stripped or stripped.startswith("#"):
            continue
        elif deeper == indent and (m := re.match(r"([\w-]+):(?:\s+(.*))?$", stripped)):
            found.append((m.group(1), (m.group(2) or "").strip(), []))
        else:
            raise Failure(f"{CI}: line not read: {line!r}")
    return found


def bare(lines):
    return [line for line in lines if line.strip() and not line.strip().startswith("#")]


def steps_of(lines):
    """A job's steps, each a dictionary of its keys as `blocks` gives them."""
    steps = []
    for line in lines:
        if line.startswith("      - "):
            steps.append(["        " + line[8:]])
        elif steps:
            steps[-1].append(line)
        elif line.strip() and not line.strip().startswith("#"):
            raise Failure(f"{CI}: line not read: {line!r}")
    keys = {"name", "uses", "with", "run", "shell", "if", "env"}
    out = []
    for step in steps:
        # A comment between two steps stands at the next step's own indent.
        while step and (not step[-1].strip() or re.match(r" {6}#", step[-1])):
            step.pop()
        entries = {key: (value, below) for key, value, below in blocks(step, 8)}
        if unknown := set(entries) - keys:
            raise Failure(f"{CI}: a step's key not read: {', '.join(sorted(unknown))}")
        if "shell" in entries and scalar(entries["shell"][0]) != "bash":
            raise Failure(f"{CI}: a step's shell not read: {entries['shell'][0]!r}")
        out.append(entries)
    return out


def environment(entry, names):
    value, below = entry
    if value:
        raise Failure(f"{CI}: env not read: {value!r}")
    lines = bare(below)
    if not lines:
        return {}
    indent = len(lines[0]) - len(lines[0].lstrip(" "))
    found = {key: fill(scalar(value), names) for key, value, _ in blocks(lines, indent)}
    if unknown := set(found) - KNOWN_VARIABLES:
        raise Failure(f"{CI}: an env's variable not read: {', '.join(sorted(unknown))}")
    return found


def triggered(below):
    """Refuses an `on:` under which a push to main or a pull request may run
    nothing."""
    events = {}
    for event, value, lines in blocks(below, 2):
        if value:
            raise Failure(f"{CI}: the trigger {event} not read: {value!r}")
        events[event] = {key: value for key, value, _ in blocks(lines, 4)}
    for event in ("push", "pull_request"):
        if event not in events:
            raise Failure(f"{CI}: it does not run on {event}")
    for event, filters in events.items():
        if filters and (event, filters) != ("push", {"branches": "[main]"}):
            raise Failure(f"{CI}: the trigger {event}'s {', '.join(sorted(filters))} not read")


def used_toolchain(step):
    """The toolchain a step's `uses:` sets up, None where it sets none up."""
    action, _, version = scalar(step["uses"][0]).partition("@")
    if action not in ACTIONS:
        raise Failure(f"{CI}: an action not read: {action!r}")
    given = {key for key, _, _ in blocks(step["with"][1], 10)} if "with" in step else set()
    if unknown := given - ACTIONS[action]:
        raise Failure(f"{CI}: {action}'s {', '.join(sorted(unknown))} not read")
    return version if action == TOOLCHAIN_ACTION else None


def matrix_entries(below):
    """The combinations of a job's `strategy:`: its `include:` entries, or the
    values of its one list; one empty combination where it has no matrix."""
    for key, value, lines in blocks(below, 6):
        if key == "fail-fast":
            continue
        if key != "matrix" or value:
            raise Failure(f"{CI}: a strategy's {key!r} not read")
        axes = blocks(lines, 8)
        if len(axes) != 1:
            raise Failure(f"{CI}: a matrix of {len(axes)} keys not read")
        axis, value, lines = axes[0]
        if axis != "include":
            return [{axis: scalar(entry)} for entry in flow(value, "[", "]")]
        entries = []
        for line in bare(lines):
            m = re.fullmatch(r" {10}- (\{.*\})", line)
            if m is None:
                raise Failure(f"{CI}: a matrix entry not read: {line!r}")
            entry = {}
            for pair in flow(m.group(1), "{", "}"):
                name, separator, text = pair.partition(":")
                if not separator:
                    raise Failure(f"{CI}: a matrix entry not read: {line!r}")
                entry[name.strip()] = scalar(text)
            entries.append(entry)
        return entries
    return [{}]


def unrolled(script):
    """The command lines of a `run:` block, continued lines joined, each
    `for name in words; do … done` repeated with its words put in."""
    lines = re.sub(r"\\\n\s*", " ", script).split("\n")
    out, loops = [], []
    for line in lines:
        line = line.strip()
        if not line or line.startswith("#"):
            continue
        if m := re.fullmatch(r"for (\w+) in ([\w.+ -]+); do", line):
            loops.append((m.group(1), m.group(2).split(), []))
        elif line == "done" and loops:
            name, words, body = loops.pop()
            target = loops[-1][2] if loops else out
            for word in words:
                target += [re.sub(rf'"\${name}"|\${name}\b', word, entry) for entry in body]
        else:
            (loops[-1][2] if loops else out).append(line)
    if loops:
        raise Failure(f"{CI}: a for loop without its done: {script!r}")
    return out


def ci_commands(text):
    """Every command ci.yml runs: (runner, its environment, its toolchain, the
    line), the runner "linux", "windows" or "macos"."""
    top = {key: (value, below) for key, value, below in blocks(text.split("\n"), 0)}
    if unknown := set(top) - {"name", "on", "env", "jobs"}:
        raise Failure(f"{CI}: the key not read: {', '.join(sorted(unknown))}")
    if "jobs" not in top or "on" not in top or top["on"][0]:
        raise Failure(f"{CI}: its jobs or its triggers not read")
    triggered(top["on"][1])
    workflow_env = environment(top["env"], {}) if "env" in top else {}
    found = []
    for job, value, below in blocks(top["jobs"][1], 2):
        keys = {key: (value, lines) for key, value, lines in blocks(below, 4)}
        if unknown := set(keys) - {"name", "runs-on", "needs", "strategy", "env", "steps"}:
            raise Failure(f"{CI}: the job {job}'s key not read: {', '.join(sorted(unknown))}")
        if value or "steps" not in keys or "runs-on" not in keys:
            raise Failure(f"{CI}: the job {job} not read")
        for entry in matrix_entries(keys["strategy"][1]) if "strategy" in keys else [{}]:
            names = {f"matrix.{key}": value for key, value in entry.items()}
            image = fill(scalar(keys["runs-on"][0]), names)
            runner = {"ubuntu": "linux", "windows": "windows", "macos": "macos"}.get(
                image.partition("-")[0]
            )
            if runner is None:
                raise Failure(f"{CI}: the job {job}'s runner not read: {image!r}")
            names["runner.os"] = {"linux": "Linux", "windows": "Windows", "macos": "macOS"}[runner]
            job_env = workflow_env | (environment(keys["env"], names) if "env" in keys else {})
            # Before a job sets one up, the image's own, a stable one.
            toolchain = STABLE
            for step in steps_of(keys["steps"][1]):
                if "if" in step:
                    condition = scalar(step["if"][0])
                    if m := re.fullmatch(r"\$\{\{(.*)\}\}", condition):
                        condition = m.group(1)
                    if not evaluate(condition, names):
                        continue
                if "uses" in step:
                    toolchain = used_toolchain(step) or toolchain
                if "run" not in step:
                    continue
                env = dict(job_env)
                if "env" in step:
                    env |= environment(step["env"], names)
                value, lines = step["run"]
                if value == "|":
                    script = "\n".join(lines)
                elif lines := bare(lines):
                    raise Failure(f"{CI}: a run's line not read: {lines[0]!r}")
                else:
                    script = value
                for line in unrolled(fill(script, names)):
                    if PLAIN_COMMAND.fullmatch(line):
                        found.append((runner, env, toolchain, line))
                    elif not OTHER_LINES.fullmatch(line):
                        raise Failure(f"{CI}: a run's line not read: {line!r}")
    return found


# ── Commands compared ───────────────────────────────────────────────────────

VALUED = {"-p", "--package", "--features", "--example", "--test", "--target", "--exclude"}
DENIAL = {"-Dwarnings", "-D warnings"}
STABLE = "stable"


def canonical(command, env=None, toolchain=STABLE):
    """(the command in one spelling, whether it denies warnings, whether it
    skips the tests that need a GPU adapter, its toolchain)."""
    env = dict(env or {})
    try:
        words = shlex.split(command)
    except ValueError:
        words = []
    while words and (words[0] == "env" or re.match(r"[A-Z_]+=", words[0]) or words[0] == "-u"):
        word = words.pop(0)
        if word == "-u":
            if not words:
                raise Failure(f"command not read: {command!r}")
            env.pop(words.pop(0), None)
        elif word != "env":
            name, _, value = word.partition("=")
            if name not in KNOWN_VARIABLES:
                raise Failure(f"{name} not read, in {command!r}")
            env[name] = value
    if words[:1] == ["scripts/run_in_runner_env.sh"] and words[1:2] != ["--prepare"]:
        words[0] = "cargo"
        env["NT_NO_GPU"] = "1"
    if words[:1] == ["cargo_tests"]:
        words[:1] = ["cargo", "test"]
    if words[:1] == ["bash"] and words[1:2] and words[1].startswith("scripts/"):
        words.pop(0)
    if words[:2] == ["python3", "-I"]:
        words.pop(1)
    if words[:1] == ["cargo"] and words[1:2] and words[1].startswith("+"):
        toolchain = words.pop(1)[1:]
    if not words or words[0] not in ("cargo", "python3") and not words[0].startswith("scripts/"):
        return " ".join(command.split()), False, False, toolchain
    denies = False
    if words[:2] == ["cargo", "doc"]:
        denies = env.get("RUSTDOCFLAGS") in DENIAL
    elif words[0] == "cargo" or words[0] == "scripts/check_strict_panic.sh":
        denies = env.get("RUSTFLAGS") in DENIAL
    after = []
    if "--" in words:
        at = words.index("--")
        words, after = words[:at], words[at:]
    if after == ["--", "-D", "warnings"]:
        denies, after = True, []
    head = 2 if words[0] in ("cargo", "python3") else 1
    options, rest = [], words[head:]
    while rest:
        word = rest.pop(0)
        if word == "--no-fail-fast":
            continue
        if word in VALUED:
            if not rest:
                raise Failure(f"command not read: {command!r}")
            value = rest.pop(0)
            if word == "--features":
                value = ",".join(sorted(value.split(",")))
            word = f"{word} {value}"
        options.append(word)
    spelling = " ".join(words[:head] + sorted(options) + after)
    return spelling, denies, env.get("NT_NO_GPU") == "1", toolchain


ENCODED = {"RUSTFLAGS": "CARGO_ENCODED_RUSTFLAGS", "RUSTDOCFLAGS": "CARGO_ENCODED_RUSTDOCFLAGS"}


def denial_hidden(command):
    """The encoded variable that, set in the caller's environment, would take
    the command's own flags away; None where it has none or unsets it."""
    unset, given = set(), []
    words = shlex.split(command)
    while words and (words[0] == "env" or re.match(r"[A-Z_]+=", words[0]) or words[0] == "-u"):
        word = words.pop(0)
        if word == "-u" and words:
            unset.add(words.pop(0))
        elif word != "env":
            given.append(word.partition("=")[0])
    return next((ENCODED[name] for name in given if name in ENCODED and ENCODED[name] not in unset), None)


def same(step, ci):
    return (
        step[0] == ci[0]
        and (ci[1] or not step[1])
        and (step[2] or not ci[2])
        and step[3] == ci[3]
    )


# ── The split ───────────────────────────────────────────────────────────────


def table_entries(table):
    """The table's covered and local entries; a wrong key or type is an error."""
    if unknown := set(table) - {"covered", "local"}:
        raise Failure(f"{TABLE}: unknown key {', '.join(sorted(unknown))}")
    for kind, lists, optional in (("covered", {"steps", "ci"}, {"rest"}), ("local", {"steps"}, set())):
        for entry in table.get(kind, []):
            label = f"{TABLE}: a [[{kind}]] entry ({entry.get('steps', ['no steps'])})"
            if missing := (lists | {"why"}) - set(entry):
                raise Failure(f"{label} has no {', '.join(sorted(missing))}")
            if unknown := set(entry) - lists - optional - {"why"}:
                raise Failure(f"{label} has an unknown key {', '.join(sorted(unknown))}")
            if not isinstance(entry["why"], str) or not entry["why"].strip():
                raise Failure(f"{label} gives no reason")
            for key in (lists | optional) & set(entry):
                value = entry[key]
                if not isinstance(value, list) or not value or not all(
                    isinstance(item, str) and item.strip() for item in value
                ):
                    raise Failure(f"{label}: {key} is not a list of strings")
    return table.get("covered", []), table.get("local", [])


def split(listing, ci_text, table):
    """(the local steps in their order, the number of CI's, the problems)."""
    steps = {}
    problems = []
    for line in listing.split("\n"):
        if not line:
            continue
        description, tab, command = line.partition("\t")
        if not tab or not description:
            raise Failure(f"check_release.sh --list-steps: line not read: {line!r}")
        if description in steps:
            problems.append(f"two steps are named {description!r}")
        steps[description] = canonical(command)
        if variable := denial_hidden(command):
            problems.append(
                f"{description!r} sets its flags where {variable} in the caller's "
                f"environment hides them; `env -u {variable}` unsets it"
            )
    if not steps:
        raise Failure("check_release.sh --list-steps names no step")
    runs = {"linux": [], "windows": [], "macos": []}
    for runner, env, toolchain, line in ci_commands(ci_text):
        runs[runner].append(canonical(line, env, toolchain))
    if not runs["linux"]:
        raise Failure(f"{CI}: no command read")

    def ci_runs(command):
        runner, colon, line = command.partition(": ")
        if not colon or runner not in ("windows", "macos"):
            runner, line = "linux", command
        wanted = canonical(line)
        return any(same(wanted, run) for run in runs[runner])

    in_ci = {name for name, step in steps.items() if any(same(step, run) for run in runs["linux"])}
    covered, local = table_entries(table)
    places = {}
    for kind, entries in (("covered", covered), ("local", local)):
        for entry in entries:
            for name in entry["steps"]:
                if name not in steps:
                    problems.append(f"{TABLE}: no step is named {name!r} ([[{kind}]])")
                elif name in places:
                    problems.append(f"{TABLE}: {name!r} is named twice")
                elif name in in_ci and not entry.get("rest"):
                    problems.append(f"{TABLE}: {name!r} needs no [[{kind}]] entry, ci.yml runs its command")
                places.setdefault(name, kind)
    for entry in covered:
        for command in entry["ci"]:
            if not ci_runs(command):
                problems.append(
                    f"{TABLE}: ci.yml does not run {command!r}, which covers {', '.join(map(repr, entry['steps']))}"
                )
        for name in entry.get("rest", []):
            if places.get(name) != "local":
                problems.append(
                    f"{TABLE}: {name!r}, the rest of {', '.join(map(repr, entry['steps']))}, is no [[local]] step"
                )
    for name in steps:
        if name not in in_ci and name not in places:
            problems.append(
                f"{name!r} is in neither: ci.yml does not run its command, and {TABLE} "
                "names it neither as covered nor as local"
            )
    names = [name for name in steps if places.get(name) == "local" and name not in in_ci]
    return names, len(steps) - len(names), problems


def list_steps():
    run = subprocess.run(
        ["bash", "scripts/check_release.sh", "--list-steps"],
        cwd=ROOT, capture_output=True, text=True,
    )
    if run.returncode != 0:
        raise Failure(f"check_release.sh --list-steps failed:\n{run.stderr.strip()}")
    return run.stdout


# ── Self-test ───────────────────────────────────────────────────────────────

SELF_TEST_CI = """\
name: CI
on:
  push:
    branches: [main]
  pull_request:
env:
  CARGO_TERM_COLOR: always

jobs:
  # a comment
  lint:
    name: Lint ${{ matrix.name }}
    runs-on: ubuntu-latest
    strategy:
      fail-fast: false
      matrix:
        include:
          - { name: "a", package: "crate-a" }
          # a comment
          - { name: "b", package: "crate-b" }
    env:
      RUSTFLAGS: -Dwarnings
    steps:
      - uses: actions/checkout@v6
      - uses: dtolnay/rust-toolchain@stable
        with:
          components: clippy
      - run: cargo clippy -p ${{ matrix.package }} --all-targets
      # a comment of the next step
      - name: Only b
        if: matrix.package == 'crate-b'
        run: |
          for target in t-one t-two; do
            bash scripts/strict.sh --target "$target" -p crate-b --lib
          done
  test:
    needs: lint
    runs-on: ${{ matrix.os }}
    strategy:
      matrix:
        os: [ubuntu-latest, windows-latest]
    steps:
      - run: cargo test -p crate-a --features y,x
        env:
          NT_NO_GPU: ${{ (matrix.os == 'ubuntu-latest' || matrix.os == 'x') && '1' || '' }}
      - if: ${{ !cancelled() }}
        run: cargo test -p crate-b
      - name: Elsewhere
        if: runner.os != 'Linux' && matrix.os == 'windows-latest'
        run: cargo check -p crate-a --all-features
"""

SELF_TEST_STEPS = [
    ("lint a", "cargo clippy --all-targets -p crate-a -- -D warnings"),
    ("strict b", "bash scripts/strict.sh -p crate-b --target t-two --lib"),
    ("test a", "cargo_tests -p crate-a --features x\\,y"),
    ("test a, runner", "scripts/run_in_runner_env.sh test -p crate-a --features x\\,y"),
    ("test b", "cargo_tests -p crate-b"),
    ("check a", "cargo check -p crate-a --all-features"),
    ("gpu a", "cargo test -p crate-a --lib"),
    ("stamp", ""),
]

SELF_TEST_TABLE = {
    "covered": [
        {
            "steps": ["test a"],
            "ci": ["NT_NO_GPU=1 cargo test -p crate-a --features x,y"],
            "rest": ["gpu a"],
            "why": "the runner has no GPU",
        },
        {
            "steps": ["check a"],
            "ci": ["windows: cargo check -p crate-a --all-features"],
            "why": "on the platform itself",
        },
    ],
    "local": [{"steps": ["gpu a", "stamp"], "why": "not in CI"}],
}


def self_test():
    import copy

    failures = []
    count = 0

    def case(label, wanted, steps=SELF_TEST_STEPS, ci=SELF_TEST_CI, table=None, number=1):
        """`wanted`: the local steps, or a part of the last of the `number`
        problems, or of the error."""
        nonlocal count
        count += 1
        listing = "".join(f"{name}\t{command}\n" for name, command in steps)
        try:
            names, _, problems = split(listing, ci, table or SELF_TEST_TABLE)
        except Failure as err:
            names, problems = [], [str(err)]
        if isinstance(wanted, list):
            if problems or names != wanted:
                failures.append(f"{label}: got {names}, {problems}")
        elif len(problems) != number or wanted not in problems[-1]:
            failures.append(f"{label}: wanted {number} problem(s), the last with {wanted!r}, got {problems}")

    def table_with(change):
        table = copy.deepcopy(SELF_TEST_TABLE)
        change(table)
        return table

    def step_as(name, command):
        return [(n, command if n == name else c) for n, c in SELF_TEST_STEPS]

    def ci_as(old, new):
        if SELF_TEST_CI.count(old) != 1:
            failures.append(f"{old!r} is not once in the self-test's workflow")
        return SELF_TEST_CI.replace(old, new)

    case("the whole split", ["gpu a", "stamp"])
    case("a step in neither", "'new' is in neither",
         steps=SELF_TEST_STEPS + [("new", "cargo test -p crate-c")])
    case("a step without a command in neither", "'new' is in neither",
         steps=SELF_TEST_STEPS + [("new", "")])
    case("a feature CI's command lacks", "'lint a' is in neither",
         steps=step_as("lint a", "cargo clippy -p crate-a --all-targets --features z -- -D warnings"))
    case("CI no longer denies warnings", "'lint a' is in neither",
         ci=ci_as("      RUSTFLAGS: -Dwarnings\n", "      RUSTFLAGS: -Wunused\n"))
    b_run = "        run: cargo test -p crate-b\n"
    for label, lines, wanted in (
        ("in an if that never holds", ("if false; then", "  cargo test -p crate-b", "fi"), "'if false; then'"),
        ("after an exit", ("exit 0", "cargo test -p crate-b"), "'exit 0'"),
        ("in a function never called", ("unused() {", "  cargo test -p crate-b", "}"), "'unused() {'"),
        ("in a heredoc", ("cat <<'EOF'", "cargo test -p crate-b", "EOF"), '"cat <<\'EOF\'"'),
        ("after set +e", ("set +e", "cargo test -p crate-b", "true"), "'set +e'"),
        ("before an operator that ends the block", ("cargo fmt && exit 0", "cargo test -p crate-b"),
         "'cargo fmt && exit 0'"),
        ("whose failure is hidden", ("cargo test -p crate-b || true",), "'cargo test -p crate-b || true'"),
    ):
        case(f"CI's command {label}", f"a run's line not read: {wanted}",
             ci=ci_as(b_run, "        run: |\n" + "".join(f"          {line}\n" for line in lines)))
    case("CI's command in bash", ["gpu a", "stamp"],
         ci=ci_as(b_run, b_run + "        shell: bash\n"))
    for shell in ("bash {0}", "pwsh", "sh"):
        case(f"CI's command in the shell {shell}", f"a step's shell not read: '{shell}'",
             ci=ci_as(b_run, b_run + f"        shell: {shell}\n"))
    case("CI's command on another toolchain", "'test b' is in neither", number=2,
         ci=ci_as("      - if: ${{ !cancelled() }}\n",
                  "      - uses: dtolnay/rust-toolchain@1.88.0\n      - if: ${{ !cancelled() }}\n"))
    case("a toolchain given beside the action's version", "dtolnay/rust-toolchain's toolchain not read",
         ci=ci_as("          components: clippy\n", "          toolchain: 1.88.0\n"))
    case("an action the script does not know", "an action not read: 'some/action'",
         ci=ci_as("      - uses: actions/checkout@v6\n", "      - uses: some/action@v1\n"))
    case("the whole workflow skips GPU tests", "'test b' is in neither", number=4,
         ci=ci_as("  CARGO_TERM_COLOR: always\n", '  NT_NO_GPU: "1"\n'))
    case("a step's variable the script does not know", "variable not read: CARGO_BUILD_TARGET",
         ci=ci_as(b_run, b_run + "        env:\n          CARGO_BUILD_TARGET: t\n"))
    case("CI no longer runs on a push", "does not run on push",
         ci=ci_as("  push:\n    branches: [main]\n", ""))
    case("CI no longer runs on a pull request", "does not run on pull_request",
         ci=ci_as("  pull_request:\n", "  workflow_call:\n"))
    case("CI runs for some paths alone", "the trigger pull_request's paths not read",
         ci=ci_as("  pull_request:\n", "  pull_request:\n    paths: [src]\n"))
    case("a shell for the whole workflow", "the key not read: defaults",
         ci=ci_as("\njobs:\n", "\ndefaults:\n  run:\n    shell: sh\njobs:\n"))
    case("CI drops a matrix entry", "'lint a' is in neither",
         ci=ci_as('          - { name: "a", package: "crate-a" }\n', ""))
    case("CI's step under another condition", "'strict b' is in neither",
         ci=ci_as("if: matrix.package == 'crate-b'", "if: matrix.package == 'crate-c'"))
    case("CI's loop loses a word", "'strict b' is in neither",
         ci=ci_as("in t-one t-two; do", "in t-one; do"))
    case("CI's command in a comment", "'test b' is in neither",
         ci=ci_as(b_run, "        run: |\n          cargo fmt\n          # cargo test -p crate-b\n"))
    case("a command that skips GPU tests does not stand for one that runs them",
         "'test a' is in neither",
         table=table_with(lambda t: t["covered"].pop(0)))
    case("CI drops a command that covers a step", "ci.yml does not run 'windows: cargo check",
         ci=ci_as("cargo check -p crate-a --all-features", "cargo check -p crate-a"))
    case("a command of another platform covers no Linux step", "ci.yml does not run 'cargo check",
         table=table_with(lambda t: t["covered"][1].update(
             ci=["cargo check -p crate-a --all-features"])))
    case("the rest of a covered step is local", "is no [[local]] step",
         table=table_with(lambda t: t["covered"][0].update(rest=["test b"])))
    case("an entry for a step CI runs itself", "'test b' needs no [[local]] entry",
         table=table_with(lambda t: t["local"][0]["steps"].append("test b")))
    case("an entry for the rest of a step CI runs itself", ["gpu a", "stamp"],
         table=table_with(lambda t: t["covered"].append({
             "steps": ["test b"], "ci": ["cargo test -p crate-b"], "rest": ["gpu a"],
             "why": "the runner has fewer fonts"})))
    case("an entry for a step that is gone", "no step is named 'gone'",
         table=table_with(lambda t: t["local"][0]["steps"].append("gone")))
    case("a step named twice in the table", "'stamp' is named twice",
         table=table_with(lambda t: t["local"][0]["steps"].append("stamp")))
    case("two steps of one name", "two steps are named 'stamp'",
         steps=SELF_TEST_STEPS + [("stamp", "")])
    case("an entry without a reason", "gives no reason",
         table=table_with(lambda t: t["local"][0].update(why=" ")))
    case("an entry without its CI command", "has no ci",
         table=table_with(lambda t: t["covered"][0].pop("ci")))
    case("a job that may fail", "key not read: continue-on-error",
         ci=ci_as("    needs: lint\n", "    continue-on-error: true\n"))
    case("a step that may fail", "key not read: continue-on-error",
         ci=ci_as("      - name: Elsewhere\n", "      - name: Elsewhere\n        continue-on-error: true\n"))
    case("an expression of another shape", "expression not read",
         ci=ci_as("!cancelled()", "contains(github.ref, 'x')"))
    case("a denial the caller's environment can hide", "`env -u CARGO_ENCODED_RUSTFLAGS` unsets it",
         steps=step_as("check a", "env RUSTFLAGS=-D\\ warnings cargo check -p crate-a --all-features"),
         ci=ci_as("        run: cargo check -p crate-a --all-features",
                  "        run: cargo check -p crate-a --all-features\n"
                  "        env:\n          RUSTFLAGS: -Dwarnings"))
    case("a documentation denial it can hide", "`env -u CARGO_ENCODED_RUSTDOCFLAGS` unsets it",
         steps=step_as("stamp", "env -u CARGO_ENCODED_RUSTFLAGS RUSTDOCFLAGS=-Dwarnings cargo doc"))
    case("a denial it cannot hide", ["gpu a", "stamp"],
         steps=step_as("stamp", "env -u CARGO_ENCODED_RUSTDOCFLAGS RUSTDOCFLAGS=-Dwarnings cargo doc"))
    case("no step listed", "names no step", steps=[])

    for line in failures:
        print("  FAIL " + line)
    if failures:
        print(f"self-test: {len(failures)} failure(s)")
        return 1
    print(f"self-test: all {count} cases pass")
    return 0


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    group = parser.add_mutually_exclusive_group()
    group.add_argument("--local-steps", action="store_true", help="print the steps CI does not run")
    group.add_argument("--self-test", action="store_true", help="run the built-in cases")
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    try:
        table = tomllib.loads((ROOT / TABLE).read_text(encoding="utf-8"))
        ci_text = (ROOT / CI).read_text(encoding="utf-8")
    except (OSError, tomllib.TOMLDecodeError) as err:
        raise Failure(str(err)) from err
    names, in_ci, problems = split(list_steps(), ci_text, table)
    if problems:
        print("\n".join(f"check_ci_split: {problem}" for problem in problems), file=sys.stderr)
        return 1
    if args.local_steps:
        print("\n".join(names))
    else:
        print(f"{in_ci} steps run in CI, {len(names)} in check_release.sh --beside-ci, none in neither.")
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Failure as error:
        print(f"check_ci_split: {error}", file=sys.stderr)
        sys.exit(2)
