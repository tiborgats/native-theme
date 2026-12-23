#!/usr/bin/env python3
"""Compare a crate's public API with its last release, by type.

`cargo semver-checks` (0.51) does not compare the types of a function's
parameters or of a public field: it passed `native_theme_iced::at_least`
taking `[Option<f32>; 2]` where 0.8.2 took `iced::Size`, and gpui's
`TabLook.padding_left` turning `Option<Pixels>`. This check compares the two
rustdoc JSON files that semver-checks wrote for its own run, under
`target/semver-checks/`, so it builds nothing and fetches nothing:

  * the release (baseline): `cache/<crate>-<version>-<target>-<hash>.json`,
    the newest cached release not above the current version whose feature
    request (the `placeholder` crate's dependency on it, in the file's
    `.metadata.json`) is the current one's, for the features the release has;
  * the working tree (current): `local-<crate>-<version>-<target>-<hash>/
    target/doc/<crate>.json`, the newest one (semver-checks rewrites it on
    each run).

So it runs after `cargo semver-checks check-release -p <crate>` on the same
tree, with the same features, as `scripts/check_release.sh` runs it.

What it compares, of every item a user can name through public modules and
public re-exports (not `#[doc(hidden)]`), under the path they name it by:
a function's and a method's parameter types, return type and generics (the
parameters' names are not compared); a public field's type; an enum variant's
kind and its fields' types; a constant's or a static's type; a type alias; a
trait's generics, bounds and items; a struct's, an enum's and a trait's
generics; the traits implemented for a type, with their generic arguments
(not the auto traits rustdoc derives). Each one the release has is reported
`GONE` where the working tree no longer has it and `CHANGED` where it differs.
A type's path counts by its last segment (`iced_core::Size` and `Size` are
one), ids and spans not at all. What it does not compare (semver-checks does):
a struct's private fields and `#[non_exhaustive]`, a function's `const`,
`unsafe` and ABI, an auto trait. An addition is never reported.

    python3 -I scripts/check_api_compat.py <crate> <version> [<semver-dir>]
    python3 -I scripts/check_api_compat.py --self-test

`<crate>` as Cargo names it (`native-theme`), `<version>` the working tree's,
`<semver-dir>` by default `target/semver-checks`. Exit 0 when nothing is gone
or changed, 1 when anything is, 2 when an input is missing or unreadable or
the two files are of different rustdoc JSON format versions.
"""

import argparse
import json
import re
import sys
from pathlib import Path

DROPPED_KEYS = ("id", "span", "docs", "links", "attrs", "deprecation")


def norm(value):
    """`value` without ids, spans and docs, each path by its last segment."""
    if isinstance(value, dict):
        out = {}
        for key, inner in value.items():
            if key in DROPPED_KEYS:
                continue
            if key == "path" and isinstance(inner, str):
                out[key] = inner.split("::")[-1]
                continue
            out[key] = norm(inner)
        return out
    if isinstance(value, list):
        return [norm(inner) for inner in value]
    return value


def signature(function):
    """A function's parameter types, return type and generics; not the
    parameters' names."""
    sig = function["sig"]
    return norm(
        {
            "inputs": [ty for _name, ty in sig["inputs"]],
            "output": sig["output"],
            "is_c_variadic": sig.get("is_c_variadic"),
            "generics": function["generics"],
        }
    )


def is_pub(item):
    return item.get("visibility") in ("public", "default")


def hidden(item):
    return any("doc(hidden)" in json.dumps(attr) for attr in item.get("attrs", []))


def public_paths(doc):
    """Every item of the crate a user can name, with each path they name it
    by: through public modules and public `use`s (globs of modules followed),
    not `#[doc(hidden)]`."""
    index = doc["index"]
    found = {}
    seen_modules = set()
    root = index[str(doc["root"])]
    todo = [(str(doc["root"]), [root["name"]])]
    while todo:
        module_id, path = todo.pop()
        if (module_id, tuple(path)) in seen_modules:
            continue
        seen_modules.add((module_id, tuple(path)))
        for child in index[module_id]["inner"]["module"]["items"]:
            item = index.get(str(child))
            if item is None or item.get("visibility") != "public" or hidden(item):
                continue
            inner = item["inner"]
            if "use" in inner:
                use = inner["use"]
                target = index.get(str(use.get("id")))
                if target is None or hidden(target):
                    continue
                if use.get("is_glob"):
                    if "module" in target["inner"]:
                        todo.append((str(use["id"]), path))
                    continue
                named = path + [use["name"]]
                if "module" in target["inner"]:
                    todo.append((str(use["id"]), named))
                else:
                    found.setdefault(str(use["id"]), set()).add("::".join(named))
            elif "module" in inner:
                todo.append((str(child), path + [item["name"]]))
            else:
                found.setdefault(str(child), set()).add("::".join(path + [item["name"]]))
    return found


def impls(index, name, impl_ids, out):
    for impl_id in impl_ids:
        item = index.get(str(impl_id))
        if item is None:
            continue
        impl = item["inner"]["impl"]
        if impl.get("is_synthetic") or impl.get("blanket_impl") is not None:
            continue
        trait = impl.get("trait")
        if trait is not None:
            args = json.dumps(norm(trait.get("args")), sort_keys=True)
            out[f"{name} impl {trait['path'].split('::')[-1]}{'' if args == 'null' else ' ' + args}"] = (
                "impl",
                True,
            )
            continue
        for member_id in impl["items"]:
            member = index.get(str(member_id))
            if member is None or not is_pub(member) or hidden(member):
                continue
            kind = next(iter(member["inner"]))
            body = member["inner"][kind]
            if kind == "function":
                out[f"{name}::{member['name']}"] = ("method", signature(body))
            else:
                out[f"{name}::{member['name']}"] = ("assoc-" + kind, norm(body))


def fields(index, name, field_ids, out):
    for field_id in field_ids:
        if field_id is None:
            continue
        field = index.get(str(field_id))
        if field is not None and is_pub(field) and not hidden(field):
            out[f"{name}.{field['name']}"] = ("field", norm(field["inner"]))


def collect(doc):
    """The compared facts of every public item, by public path."""
    index = doc["index"]
    out = {}
    for item_id, paths in public_paths(doc).items():
        item = index.get(item_id)
        if item is None:
            continue
        kind = next(iter(item["inner"]))
        body = item["inner"][kind]
        for name in paths:
            if kind == "function":
                out[name] = ("fn", signature(body))
            elif kind in ("constant", "static"):
                out[name] = (kind, norm(body.get("type")))
            elif kind == "type_alias":
                out[name] = (kind, norm(body))
            elif kind == "struct":
                out[name] = ("struct", norm(body["generics"]))
                shape = body["kind"]
                if isinstance(shape, dict) and "plain" in shape:
                    fields(index, name, shape["plain"]["fields"], out)
                elif isinstance(shape, dict) and "tuple" in shape:
                    for position, field_id in enumerate(shape["tuple"]):
                        field = index.get(str(field_id)) if field_id is not None else None
                        if field is not None and is_pub(field):
                            out[f"{name}.{position}"] = ("field", norm(field["inner"]))
                impls(index, name, body.get("impls", []), out)
            elif kind == "enum":
                out[name] = ("enum", norm(body["generics"]))
                for variant_id in body["variants"]:
                    variant = index.get(str(variant_id))
                    if variant is None or hidden(variant):
                        continue
                    shape = variant["inner"]["variant"]["kind"]
                    variant_name = f"{name}::{variant['name']}"
                    if isinstance(shape, dict) and "struct" in shape:
                        out[variant_name] = ("variant", "struct")
                        fields(index, variant_name, shape["struct"]["fields"], out)
                    elif isinstance(shape, dict) and "tuple" in shape:
                        types = []
                        for field_id in shape["tuple"]:
                            field = index.get(str(field_id)) if field_id is not None else None
                            types.append(norm(field["inner"]) if field is not None else None)
                        out[variant_name] = ("variant", {"tuple": types})
                    else:
                        out[variant_name] = ("variant", norm(shape))
                impls(index, name, body.get("impls", []), out)
            elif kind == "trait":
                out[name] = ("trait", norm({"generics": body["generics"], "bounds": body["bounds"]}))
                for member_id in body["items"]:
                    member = index.get(str(member_id))
                    if member is None or hidden(member):
                        continue
                    member_kind = next(iter(member["inner"]))
                    member_body = member["inner"][member_kind]
                    facts = (
                        signature(member_body)
                        if member_kind == "function"
                        else norm(member_body)
                    )
                    out[f"{name}::{member['name']}"] = ("trait-" + member_kind, facts)
    return out


def compare(baseline, current):
    """The lines naming each item of `baseline` gone or changed in `current`."""
    old, new = collect(baseline), collect(current)
    lines = []
    for name in sorted(old):
        if name not in new:
            lines.append(f"GONE    {name} ({old[name][0]})")
        elif old[name][1] != new[name][1]:
            lines.append(f"CHANGED {name} ({old[name][0]})")
            lines.append("    was: " + json.dumps(old[name][1], sort_keys=True)[:1500])
            lines.append("    now: " + json.dumps(new[name][1], sort_keys=True)[:1500])
    return lines


# ── Finding semver-checks' files ───────────────────────────────────────────


def version_key(text):
    return tuple(int(part) for part in text.split("_"))


def feature_request(dependencies, crate):
    """The features and the default-features flag a manifest's dependency on
    `crate` asks for, or None."""
    for dependency in dependencies:
        if dependency.get("name") == crate:
            return set(dependency.get("features", [])), dependency.get("uses_default_features", True)
    return None


def local_request(manifest, crate):
    """The same, read from a `local-*` placeholder's Cargo.toml."""
    import tomllib

    data = tomllib.loads(manifest.read_text(encoding="utf-8"))
    dependency = data.get("dependencies", {}).get(crate)
    if not isinstance(dependency, dict):
        return None
    return set(dependency.get("features", [])), dependency.get("default-features", True)


def find_inputs(semver_dir, crate, version):
    """The baseline and the current rustdoc JSON, or the reason none fits."""
    stem = crate.replace("-", "_")
    current_version = version.replace(".", "_")
    locals_ = sorted(
        (
            path
            for path in semver_dir.glob(f"local-{stem}-{current_version}-*/target/doc/{stem}.json")
        ),
        key=lambda path: path.stat().st_mtime,
    )
    if not locals_:
        return None, (
            f"no rustdoc JSON of the working tree's {crate} {version} under {semver_dir}: "
            f"run `cargo semver-checks check-release -p {crate}` first"
        )
    current = locals_[-1]
    request = local_request(current.parents[2] / "Cargo.toml", crate)
    if request is None:
        return None, f"{current.parents[2] / 'Cargo.toml'} names no dependency on {crate}"
    pattern = re.compile(rf"^{re.escape(stem)}-(\d+_\d+_\d+)-.+\.json$")
    candidates = []
    for path in (semver_dir / "cache").glob(f"{stem}-*.json"):
        match = pattern.match(path.name)
        if match is None or path.name.endswith(".metadata.json"):
            continue
        released = match.group(1)
        if version_key(released) > version_key(current_version):
            continue
        metadata_path = path.with_name(path.name[: -len(".json")] + ".metadata.json")
        try:
            metadata = json.loads(metadata_path.read_text(encoding="utf-8"))
        except (OSError, ValueError):
            continue
        packages = metadata.get("packages", [])
        placeholder = next((p for p in packages if p.get("name") == "placeholder"), None)
        release = next((p for p in packages if p.get("name") == crate), None)
        if placeholder is None or release is None:
            continue
        asked = feature_request(placeholder.get("dependencies", []), crate)
        if asked is None:
            continue
        known = set(release.get("features", {})) | {"default"}
        if asked[1] == request[1] and asked[0] == request[0] & known:
            candidates.append((version_key(released), path))
    if not candidates:
        return None, (
            f"no cached release of {crate} under {semver_dir / 'cache'} with the features "
            f"{sorted(request[0])} of {current.parents[2].name}: run `cargo semver-checks "
            f"check-release -p {crate}` first"
        )
    return (max(candidates)[1], current), None


def load(path):
    with open(path, encoding="utf-8") as handle:
        return json.load(handle)


def check(crate, version, semver_dir):
    try:
        found, why = find_inputs(Path(semver_dir), crate, version)
        if found is None:
            print(f"check_api_compat: {why}", file=sys.stderr)
            return 2
        baseline_path, current_path = found
        baseline, current = load(baseline_path), load(current_path)
    except (OSError, ValueError, KeyError) as error:
        print(f"check_api_compat: an input does not read: {error}", file=sys.stderr)
        return 2
    if baseline.get("format_version") != current.get("format_version"):
        print(
            f"check_api_compat: {baseline_path} is rustdoc JSON format "
            f"{baseline.get('format_version')}, {current_path} format {current.get('format_version')}",
            file=sys.stderr,
        )
        return 2
    try:
        lines = compare(baseline, current)
    except (KeyError, TypeError, StopIteration) as error:
        print(f"check_api_compat: a rustdoc JSON item of an unread form: {error!r}", file=sys.stderr)
        return 2
    print(f"{crate} {baseline.get('crate_version')} ({baseline_path.name}) -> {version} ({current_path.parents[2].name})")
    if lines:
        print("\n".join(lines))
        print(f"{sum(1 for line in lines if not line.startswith(' '))} public item(s) gone or changed")
        return 1
    print("no public item gone or changed")
    return 0


# ── Self-test ──────────────────────────────────────────────────────────────


def path_type(name, item_id=1000):
    return {"resolved_path": {"path": name, "id": item_id, "args": None}}


def primitive(name):
    return {"primitive": name}


class Doc:
    """A rustdoc JSON document built item by item, in the form of format
    version 61, the subset `collect` reads."""

    def __init__(self):
        self.index = {}
        self.next_id = 1
        self.root = self.add("demo", {"module": {"items": [], "is_crate": True, "is_stripped": False}})

    def add(self, name, inner, visibility="public", attrs=()):
        item_id = self.next_id
        self.next_id += 1
        self.index[str(item_id)] = {
            "id": item_id,
            "crate_id": 0,
            "name": name,
            "span": {"filename": "src/lib.rs", "begin": [item_id, 1], "end": [item_id, 2]},
            "visibility": visibility,
            "docs": f"item {item_id}",
            "links": {},
            "attrs": list(attrs),
            "deprecation": None,
            "inner": inner,
        }
        return item_id

    def module(self, name, parent=None, visibility="public"):
        module_id = self.add(name, {"module": {"items": [], "is_crate": False, "is_stripped": False}}, visibility)
        self.place(module_id, parent)
        return module_id

    def place(self, item_id, parent=None):
        parent = self.root if parent is None else parent
        self.index[str(parent)]["inner"]["module"]["items"].append(item_id)

    def use(self, target, name, parent=None):
        self.place(self.add(None, {"use": {"source": name, "name": name, "id": target, "is_glob": False}}), parent)

    def function(self, name, inputs, output=None, parent=None, place=True):
        item_id = self.add(
            name,
            {
                "function": {
                    "sig": {"inputs": inputs, "output": output, "is_c_variadic": False},
                    "generics": {"params": [], "where_predicates": []},
                    "header": {"is_const": False, "is_unsafe": False, "is_async": False, "abi": "Rust"},
                    "has_body": True,
                }
            },
        )
        if place:
            self.place(item_id, parent)
        return item_id

    def struct(self, name, field_types, methods=(), parent=None):
        field_ids = [self.add(field, {"struct_field": ty}) for field, ty in field_types]
        impl_id = self.add(
            None,
            {
                "impl": {
                    "is_unsafe": False,
                    "generics": {"params": [], "where_predicates": []},
                    "provided_trait_methods": [],
                    "trait": None,
                    "for": path_type(name),
                    "items": list(methods),
                    "is_negative": False,
                    "is_synthetic": False,
                    "blanket_impl": None,
                }
            },
            visibility="default",
        )
        item_id = self.add(
            name,
            {
                "struct": {
                    "kind": {"plain": {"fields": field_ids, "has_stripped_fields": False}},
                    "generics": {"params": [], "where_predicates": []},
                    "impls": [impl_id],
                }
            },
        )
        self.place(item_id, parent)
        return item_id

    def enum(self, name, variants, parent=None):
        variant_ids = [
            self.add(variant, {"variant": {"kind": "plain", "discriminant": None}}, visibility="default")
            for variant in variants
        ]
        item_id = self.add(
            name,
            {
                "enum": {
                    "generics": {"params": [], "where_predicates": []},
                    "has_stripped_variants": False,
                    "variants": variant_ids,
                    "impls": [],
                }
            },
        )
        self.place(item_id, parent)
        return item_id

    def json(self):
        return {
            "root": self.root,
            "crate_version": "0.0.0",
            "includes_private": False,
            "index": self.index,
            "paths": {},
            "external_crates": {},
            "format_version": 61,
        }


def release(
    size_type="iced_core::Size",
    padding=path_type("Pixels"),
    variants=("Start", "Center", "End"),
    parameter="min",
    in_private_module=False,
    with_hidden=True,
):
    """A crate of one function, one struct with a method and a field, one enum
    and a doc(hidden) function; each argument changes one fact."""
    doc = Doc()
    doc.function("at_least", [[parameter, path_type(size_type)]], primitive("bool"))
    method = doc.function("width", [["self", {"generic": "Self"}]], primitive("f32"), place=False)
    home = doc.module("tab", visibility="crate") if in_private_module else None
    look = doc.struct("TabLook", [("padding_left", padding)], methods=[method], parent=home)
    if in_private_module:
        doc.use(look, "TabLook")
    doc.enum("Align", variants)
    if with_hidden:
        internal = doc.function("internal", [], None)
        doc.index[str(internal)]["attrs"] = [{"other": "#[doc(hidden)]"}]
    return doc.json()


def self_test():
    base = release()
    cases = [
        ("the same crate", release(), []),
        ("a type's path spelt otherwise", release(size_type="Size"), []),
        ("a parameter renamed", release(parameter="minimum"), []),
        ("a struct moved into a private module and re-exported", release(in_private_module=True), []),
        ("a doc(hidden) function gone", release(with_hidden=False), []),
        ("a variant added", release(variants=("Start", "Center", "End", "Fill")), []),
        (
            "a changed parameter type",
            release(size_type="SizeAxes"),
            ["CHANGED demo::at_least (fn)"],
        ),
        (
            "a changed field type",
            release(padding={"resolved_path": {"path": "Option", "id": 7, "args": {"angle_bracketed": {"args": [{"type": path_type("Pixels")}], "constraints": []}}}}),
            ["CHANGED demo::TabLook.padding_left (field)"],
        ),
        (
            "a removed variant",
            release(variants=("Start", "End")),
            ["GONE    demo::Align::Center (variant)"],
        ),
    ]
    failures = []
    for title, current, expected in cases:
        got = [line for line in compare(base, current) if not line.startswith(" ")]
        if got != expected:
            failures.append(f"{title}: expected {expected}, got {got}")
    for failure in failures:
        print(f"FAIL {failure}")
    if failures:
        print(f"self-test: {len(failures)} failure(s)")
        return 1
    print(f"self-test: {len(cases)} cases pass")
    return 0


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--self-test", action="store_true", help="run the built-in cases and exit")
    parser.add_argument("crate", nargs="?", help="the crate, as Cargo names it")
    parser.add_argument("version", nargs="?", help="the working tree's version of it")
    parser.add_argument("semver_dir", nargs="?", default="target/semver-checks", help="semver-checks' folder")
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    if not args.crate or not args.version:
        parser.print_usage(sys.stderr)
        return 2
    return check(args.crate, args.version, args.semver_dir)


if __name__ == "__main__":
    sys.exit(main())
