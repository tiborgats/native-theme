#!/usr/bin/env python3
"""Check that check_release.sh makes every step it lists, without building
anything.

Run from anywhere in the repository:

    python3 -I scripts/check_release_self_test.py

It runs the whole script, in the full run and with --beside-ci, in a synthetic
repository (this tree's scripts, ci.yml, manifest and archive index) whose
`cargo`, `rustup`, `python3` and `bash` only record their arguments and answer
what the script reads of them: the workspace's real `cargo metadata`, the
cross-target standard libraries as installed, and as many passed tests as a
command names. `bash -c`, `python3 -c`, the listing and check_ci_split.py
--local-steps run for real. Then

  * the steps made are those of `check_release.sh --list-steps`: in the full
    run every one but those of other modes alone (OTHER_MODES), with
    --beside-ci the `[[local]]` ones of scripts/ci_split.toml;
  * the command the listing gives for a step was run, for every step whose
    command is not one of the script's own functions or a `-c` program;
  * --beside-ci records the commit it passed on, and does not where a step
    fails or is not made, where the tree has tracked changes, at the start or
    at the end, or where no branch of origin holds HEAD.

Exits 0 when all of it holds, 1 with each difference, 2 when an input cannot be
read. Requires Python 3.11 (`tomllib`), bash, git, jq and cargo.
"""

import json
import os
import shlex
import shutil
import subprocess
import sys
import tempfile
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
RECORD = "target/check-release-beside-ci"

# The steps the full run does not make, by the start of their description:
# --commit's and --beside-ci's own.
OTHER_MODES = (
    "MSRV: the six checks are ci.yml's msrv job",
    "known errors: the form of the classes and the findings",
    "step cache: self-test",
    "host tests (",
)

COPIED = [
    "Cargo.toml",
    "Cargo.lock",
    ".github/workflows/ci.yml",
    "connectors/native-theme-gpui/Cargo.toml",
    "docs/archive",
    "scripts",
]

# The shebang names bash by its path: through `env` it would find itself.
STUB = """\
#!@BASH@
name=${0##*/}
case "$name $*" in
    "bash -c "* | "bash scripts/check_release.sh "*) exec @BASH@ "$@" ;;
    "python3 -c "* | "python3 -I scripts/check_ci_split.py --local-steps") exec @PYTHON@ "$@" ;;
esac
{ printf "%q " "$name" "$@"; echo; } >>"$STUB_CALLS"
if [ -n "${STUB_EDITS-}" ] && [ "$name $*" = "$STUB_EDITS" ]; then
    echo "# edited" >>Cargo.lock
fi
if [ -n "${STUB_FAILS-}" ] && [ "$name $*" = "$STUB_FAILS" ]; then
    exit 1
fi
case "$name $*" in
    "cargo metadata "*) cat "$STUB_METADATA" ;;
    "cargo pkgid "*) echo "path+file:///native-theme#0.0.0" ;;
    "rustup target list --installed")
        printf "%s\\n" x86_64-pc-windows-gnu x86_64-pc-windows-msvc x86_64-apple-darwin
        ;;
    *" --list") echo "a: test" ;;
    *)
        named=0
        for word in "$@"; do
            [[ $word != *::* ]] || named=$((named + 1))
        done
        echo "test result: ok. $((named > 0 ? named : 1)) passed; 0 failed"
        ;;
esac
"""

# The script as its command line runs it ($0 is its path), then the steps it
# made, one a line.
RUN = """\
trap 'printf "%s\\n" "${!STEPS_MADE[@]}" >"$SELF_TEST_MADE"' EXIT
source scripts/check_release.sh "$@"
"""


class Failure(Exception):
    """An input that cannot be read."""


def output_of(command, cwd, env=None):
    run = subprocess.run(command, cwd=cwd, env=env, capture_output=True, text=True)
    if run.returncode != 0:
        raise Failure(f"{shlex.join(command)} failed:\n{run.stdout}{run.stderr}")
    return run.stdout


def program(words):
    """A command's words without `env`, its variables and the `bash` before a
    script, `cargo_tests` read as the `cargo test` it is in both modes."""
    words = list(words)
    if words[:1] == ["env"]:
        words.pop(0)
        while words and (words[0] == "-u" or "=" in words[0]):
            del words[: 2 if words[0] == "-u" else 1]
    if words[:1] == ["cargo_tests"]:
        words[:1] = ["cargo", "test"]
    if words[:1] == ["bash"] and words[1:2] and words[1].startswith("scripts/"):
        words.pop(0)
    return words


class Synthetic:
    """The repository the script runs in, and its stubs."""

    def __init__(self, work):
        self.work = work
        self.repo = work / "repo"
        self.failures = []
        for name in COPIED:
            source, target = ROOT / name, self.repo / name
            target.parent.mkdir(parents=True, exist_ok=True)
            if source.is_dir():
                shutil.copytree(source, target, ignore=shutil.ignore_patterns("__pycache__"))
            else:
                shutil.copy(source, target)
        metadata = output_of(["cargo", "metadata", "--no-deps", "--format-version", "1"], ROOT)
        for package in json.loads(metadata)["packages"]:
            examples = Path(package["manifest_path"]).parent / "examples"
            if examples.is_dir():
                (self.repo / examples.relative_to(ROOT)).mkdir(parents=True)
        (work / "metadata").write_text(metadata.replace(str(ROOT), str(self.repo)), encoding="utf-8")
        bash, python = shutil.which("bash"), sys.executable
        if bash is None:
            raise Failure("bash not found")
        (work / "bin").mkdir()
        for name in ("cargo", "rustup", "python3", "bash", "x86_64-w64-mingw32-gcc"):
            stub = work / "bin" / name
            stub.write_text(
                STUB.replace("@BASH@", shlex.quote(bash)).replace("@PYTHON@", shlex.quote(python)),
                encoding="utf-8",
            )
            stub.chmod(0o755)
        (work / "cargo-home/registry/src").mkdir(parents=True)
        self.env = {
            name: value for name, value in os.environ.items() if not name.startswith(("GIT_", "STUB_"))
        } | {
            "PATH": f"{work / 'bin'}:{os.environ.get('PATH', '')}",
            "CARGO_HOME": str(work / "cargo-home"),
            "STUB_CALLS": str(work / "calls"),
            "STUB_METADATA": str(work / "metadata"),
            "SELF_TEST_MADE": str(work / "made"),
            "PYTHONDONTWRITEBYTECODE": "1",
        }
        self.git("init", "-q")
        self.commit("start")
        self.push()

    def git(self, *args):
        return output_of(["git", *args], self.repo, self.env).strip()

    def commit(self, message):
        self.git("add", "-A")
        self.git(
            "-c", "user.name=t", "-c", "user.email=t@localhost", "-c", "commit.gpgsign=false",
            "commit", "-q", "--no-verify", "-m", message,
        )

    def push(self):
        self.git("update-ref", "refs/remotes/origin/main", "HEAD")

    def head(self):
        return self.git("rev-parse", "HEAD")

    def recorded(self):
        """The commit --beside-ci says it passed on, or None."""
        record = self.repo / RECORD
        return record.read_text(encoding="utf-8").strip() if record.is_file() else None

    def expect(self, label, got, wanted):
        if got != wanted:
            self.failures.append(f"{label}: got {got!r}, wanted {wanted!r}")

    def run(self, *args, **stub):
        """(exit code, output, the steps made, the recorded commands)."""
        for name in ("calls", "made"):
            (self.work / name).write_text("", encoding="utf-8")
        run = subprocess.run(
            ["bash", "-c", RUN, "scripts/check_release.sh", *args],
            cwd=self.repo, env=self.env | stub, text=True,
            stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
        )
        made = (self.work / "made").read_text(encoding="utf-8").splitlines()
        calls = (self.work / "calls").read_text(encoding="utf-8").splitlines()
        return run.returncode, run.stdout, set(filter(None, made)), calls

    def whole_run(self, label, steps, wanted, *args):
        """Runs the mode `args` and compares it with the listing: `steps`, each
        step's command by its description, of which the mode makes `wanted`.
        Returns the number of steps whose command was compared."""
        status, output, made, calls = self.run(*args)
        if status != 0:
            self.failures.append(f"{label}: exit {status}:\n{output}")
        for name in sorted(wanted - made):
            self.failures.append(f"{label}: {name!r} is listed and was not made")
        for name in sorted(made - wanted):
            self.failures.append(f"{label}: {name!r} was made and is not this mode's")
        ran = [program(shlex.split(call)) for call in calls]
        compared = 0
        for name in sorted(wanted & made):
            words = program(shlex.split(steps[name]))
            if not words or words[1:2] == ["-c"]:
                continue
            if words[0] not in ("cargo", "python3") and not words[0].startswith("scripts/"):
                continue
            compared += 1
            if not any(call[: len(words)] == words for call in ran):
                self.failures.append(f"{label}: {name!r} did not run its command, {shlex.join(words)}")
        return compared


def listed_steps(synthetic):
    listing = output_of(["bash", "scripts/check_release.sh", "--list-steps"], synthetic.repo, synthetic.env)
    steps = {}
    for line in listing.splitlines():
        description, _, command = line.partition("\t")
        steps[description] = command
    if not steps:
        raise Failure("check_release.sh --list-steps names no step")
    return steps


def local_steps():
    with open(ROOT / "scripts/ci_split.toml", "rb") as table:
        return {step for entry in tomllib.load(table)["local"] for step in entry["steps"]}


def main():
    with tempfile.TemporaryDirectory() as directory:
        synthetic = Synthetic(Path(directory).resolve())
        expect = synthetic.expect
        steps = listed_steps(synthetic)
        local = local_steps()

        full = {name for name in steps if not name.startswith(OTHER_MODES)}
        in_full = synthetic.whole_run("the full run", steps, full)
        expect("the full run's record", synthetic.recorded(), None)
        in_beside = synthetic.whole_run("--beside-ci", steps, local, "--beside-ci")
        expect("--beside-ci's record", synthetic.recorded(), synthetic.head())

        # Each refusal of --beside-ci, from a tree it has passed on.
        def refused(label, reason, makes_steps, **stub):
            status, output, made, _ = synthetic.run("--beside-ci", "--keep-going", **stub)
            expect(f"{label}: exit", status, 1)
            if reason not in output:
                synthetic.failures.append(f"{label}: {reason!r} is not in its output:\n{output}")
            expect(f"{label}: makes steps", bool(made), makes_steps)

        refused("a failing step", "one skrifa", True,
                STUB_FAILS="cargo tree -p native-theme-egui --target all -d")
        expect("the record after a failing step", synthetic.recorded(), None)
        refused("a tracked change during the run", "at the end of the run: the tree has tracked changes",
                True, STUB_EDITS="cargo tree -p native-theme-egui --target all -d")
        expect("the record after a change during the run", synthetic.recorded(), None)
        refused("a tracked change", "the tree has tracked changes", False)
        synthetic.commit("edited")
        refused("a commit that is not pushed", "no branch of origin holds", False)

        script = synthetic.repo / "scripts/check_release.sh"
        text = script.read_text(encoding="utf-8")
        planted = text.replace('\nrun_check "one skrifa', '\n[[ ! $LIST_STEPS ]] || run_check "one skrifa')
        expect("the planted condition", planted != text, True)
        script.write_text(planted, encoding="utf-8")
        synthetic.commit("a step under a condition")
        synthetic.push()
        refused("a step not made", "one skrifa (native-theme-egui): not made", True)
        expect("the record after a step not made", synthetic.recorded(), None)

        for failure in synthetic.failures:
            print(f"  FAIL {failure}")
        if synthetic.failures:
            print(f"self-test: {len(synthetic.failures)} failure(s)")
            return 1
    print(
        f"self-test: the full run makes its {len(full)} of the {len(steps)} listed steps "
        f"({in_full} commands compared), --beside-ci its {len(local)} ({in_beside} compared)"
    )
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (Failure, OSError, KeyError, ValueError) as error:
        print(f"check_release_self_test: {error}", file=sys.stderr)
        sys.exit(2)
