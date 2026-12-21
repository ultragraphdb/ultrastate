#!/usr/bin/env python3
# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0
"""Check the generated crates under examples/, or below another repository's root: each folder whose
Cargo.toml carries the generated-code header, outside folders named `target` and hidden ones.

    scripts/check-generated.py      # check every generated file against the hash in its
                                    # header; regenerate and compare too if
                                    # ULTRASTATE_GENERATOR names the generator binary
    scripts/check-generated.py examples/paxos/paxos_single
                                    # the same for the crates below these folders alone
    scripts/check-generated.py --root DIR [FOLDER]...
                                    # the same for the repository at DIR, with FOLDER below it

Another repository must refuse the errors and pin the tla-rs of this checkout:
`conformance/refused/checks.txt` the same, byte for byte, and the same commit in
`conformance/pins`. Else the script names what differs and checks nothing.

The hash check needs nothing but Python. A file whose code no longer matches the SHA-256 on its
`Content:` line was edited by hand, and a file under src/ or tests/ without the header was not
generated.

The regeneration runs each `Command:` line (from the crates' Cargo.toml) once from the
repository's root, with its flags and the file names of its configurations, but with the folders the
crates' `config.path` names, so a move needs no regeneration. That is the nearest one above the
crates, else the one whose specification the recorded command names. It adds
`--skip_obligations`: the obligations decide whether the generator writes, not what. It writes into
a temporary folder beside the crates' folder and compares each crate the command wrote with the
committed one:
- files whose headers name other `Inputs:` mean that the specification or the model changed and
  nobody regenerated. That is a problem, whether or not the code differs;
- with the same inputs, other code means that the generator changed. The crate lags behind the
  generator: the script names it and the files that differ, and does not fail;
- other differences between the headers are none.
One command may write several crates, such as a core and its check crate (`--check_crate`); a crate
it writes that is not committed is a problem too. Without ULTRASTATE_GENERATOR the regeneration is
skipped, and the script says so.

Exits 1 if it finds a problem, or if a folder named holds no generated crate.
"""
import argparse
import hashlib
import itertools
import os
import pathlib
import subprocess
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
sys.dont_write_bytecode = True
sys.path.insert(0, str(ROOT / "scripts"))
import other_root  # noqa: E402
import spec_paths  # noqa: E402

MARK = "GENERATED CODE. DO NOT EDIT"
SKIP = "--skip_obligations"
# The option that names a second configuration, for the sizes of the core.
SIZES = "--sizes="
CHECKS = "conformance/refused/checks.txt"


def is_comment(text):
    """Whether `text` is a line of a generated file's header."""
    return text in ("//", "#") or text.startswith(("// ", "# "))


def code_of(text):
    """The code of a generated file below its header, which is the leading comment lines and the
    blank lines after them, as the generator hashes it."""
    lines = text.split("\n")
    if lines[-1] == "":
        lines.pop()
    start = 0
    while start < len(lines) and is_comment(lines[start]):
        start += 1
    while start < len(lines) and lines[start] == "":
        start += 1
    return "\n".join(lines[start:]) + "\n"


def header_of(text):
    """The header of a generated file: its leading comment lines."""
    return list(itertools.takewhile(is_comment, text.split("\n")))


def field(header, name):
    """The value of a header line `<mark> <name>: <value>`, or None."""
    for line in header:
        _, _, rest = line.partition(f"{name}:")
        if rest and line.lstrip("/# ").startswith(f"{name}:"):
            return rest.strip()
    return None


def recorded_hash(header):
    value = field(header, "Content")
    return value.removeprefix("sha256").strip() if value else None


def generated_crates(root, folders=()):
    """Each generated crate's folder below `root`, from its Cargo.toml's header: those below
    `folders`, paths from the root, or every one without them."""
    below = [(root / folder).resolve() for folder in folders]
    crates = []
    for manifest in other_root.files(other_root.searched(root, ROOT), "Cargo.toml"):
        if below and not any(folder in manifest.parents for folder in below):
            continue
        if MARK in manifest.read_text(encoding="utf-8"):
            crates.append(manifest.parent)
    return crates


def crate_files(crate):
    """The crate's manifest and every file under src/ and tests/, as paths relative to the crate."""
    files = [pathlib.Path("Cargo.toml")]
    for folder in ("src", "tests"):
        files += sorted(p.relative_to(crate) for p in (crate / folder).rglob("*") if p.is_file())
    return files


def check_hashes(crate):
    """Problems with the crate's files as committed: no header, or code that differs from its
    hash."""
    problems = []
    for rel in crate_files(crate):
        text = (crate / rel).read_text(encoding="utf-8")
        header = header_of(text)
        if not any(MARK in line for line in header):
            problems.append(f"{rel}: not generated")
            continue
        recorded = recorded_hash(header)
        actual = hashlib.sha256(code_of(text).encode("utf-8")).hexdigest()
        if recorded != actual:
            problems.append(f"{rel}: edited by hand (recorded {recorded}, actual {actual})")
    return problems


def headers(crate):
    """Each file of the crate, relative, with its header."""
    return {rel: header_of((crate / rel).read_text(encoding="utf-8")) for rel in crate_files(crate)}


def command_of(crate):
    """The crate's recorded command, or None."""
    return field(header_of((crate / "Cargo.toml").read_text(encoding="utf-8")), "Command")


def compare(committed, fresh):
    """The problems of the committed crate against its fresh generation, and what lags in it: one
    sentence for each file whose code differs. Where the inputs differ, these are problems too."""
    if not fresh.is_dir():
        return [f"the generator wrote no crate {committed.name}"], []
    old, new = headers(committed), headers(fresh)
    differing = []
    for rel in sorted(set(old) | set(new)):
        if rel not in new:
            differing.append(f"{rel}: committed, but not generated")
        elif rel not in old:
            differing.append(f"{rel}: generated, but not committed")
        elif recorded_hash(old[rel]) != recorded_hash(new[rel]):
            differing.append(f"{rel}: differs from a fresh generation")
    given, read = ({field(header, "Inputs") or "none" for header in files.values()}
                   for files in (old, new))
    if given == read:
        return [], differing
    return [f"Cargo.toml: the headers name the inputs {', '.join(sorted(given))}, the "
            f"specification and the model are {', '.join(sorted(read))}: generate the crate again",
            *differing], []


def paths_of(crate, spec, root):
    """The folders of the specification of `crate`, whose command names the folder `spec` from the
    root: those of the nearest `config.path` above it, else of the one below the root that names
    this specification; None without any."""
    if above := spec_paths.find(crate):
        return above
    for file in other_root.files(root, spec_paths.FILE):
        paths = spec_paths.read(file.parent)
        if paths["spec"].resolve() == (root / spec).resolve():
            return paths
    return None


def check_regenerated(command, crates, generator, root):
    """What running `command`, recorded by each of `crates`, into a temporary folder finds: the
    problems and what lags, each by crate, and for a crate the command writes that is not committed,
    by its name."""
    args = command.split()
    # gen is ultrastate_codegen's binary.
    if args[0] != "gen":
        return {crate: [f"Cargo.toml: a command for {args[0]}, not gen"] for crate in crates}, {}
    # The last three arguments are the spec folder, the configuration and the out folder; each
    # crate lands in <out>/<name>.
    paths = paths_of(crates[0], args[-3], root)
    if paths is None:
        none = (f"Cargo.toml: no {spec_paths.FILE} above the crate, and none names the "
                f"specification {args[-3]}")
        return {crate: [none] for crate in crates}, {}
    config = paths["config"] / pathlib.PurePath(args[-2]).name
    flags = [f"{SIZES}{paths['config'] / pathlib.PurePath(flag).name}" if flag.startswith(SIZES)
             else flag for flag in args[1:-3]]
    if SKIP not in flags:
        flags.append(SKIP)
    with tempfile.TemporaryDirectory(dir=crates[0].parent.parent,
                                     prefix=".check-generated-") as tmp:
        run = subprocess.run([generator, *flags, paths["spec"], config, tmp], cwd=root,
                             capture_output=True, text=True)
        if run.returncode != 0:
            return {crate: [f"the generator failed:\n{run.stderr.strip()}"] for crate in crates}, {}
        problems, lagging = {}, {}
        for crate in crates:
            problems[crate], lagging[crate] = compare(crate, pathlib.Path(tmp) / crate.name)
        out = crates[0].parent
        committed = {crate.resolve() for crate in generated_crates(root)}
        for fresh in sorted(pathlib.Path(tmp).iterdir()):
            if (out / fresh.name).resolve() not in committed:
                problems[out / fresh.name] = ["generated, but not committed"]
    return problems, lagging


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--root", type=pathlib.Path, default=ROOT,
                        help="the repository to check; this one by default")
    parser.add_argument("folders", nargs="*", help="check the crates below these folders alone")
    args = parser.parse_args()
    root, folders = args.root.resolve(), args.folders
    if differing := other_root.differences(root, ROOT, [CHECKS], ["tla-rs"]):
        print("\n".join(differing))
        return 1
    empty = [folder for folder in folders if not generated_crates(root, [folder])]
    if empty:
        print(f"no generated crates under {', '.join(empty)}")
        return 1
    crates = generated_crates(root, folders)
    if not crates:
        print("no generated crates under examples/" if root == ROOT
              else f"no generated crates below {root}")
        return 0
    generator = os.environ.get("ULTRASTATE_GENERATOR")
    problems, lagging = {crate: check_hashes(crate) for crate in crates}, {}
    if generator:
        by_command = {}
        for crate in crates:
            command = command_of(crate)
            if command:
                by_command.setdefault(command, []).append(crate)
            else:
                problems[crate].append("Cargo.toml: no Command: line to regenerate from")
        for command, group in by_command.items():
            found, behind = check_regenerated(command, group, generator, root)
            lagging.update(behind)
            for crate, sentences in found.items():
                problems.setdefault(crate, []).extend(sentences)
    failed = False
    for crate, found in problems.items():
        name = crate.relative_to(root)
        for problem in found:
            print(f"{name}/{problem}" if crate.is_dir() else f"{name}: {problem}")
        failed |= bool(found)
        if lagging.get(crate):
            print(f"{name}: lags behind the generator, with the same inputs:")
            for difference in lagging[crate]:
                print(f"  {difference}")
        elif not found:
            checked = "hashes and regeneration" if generator else "hashes"
            print(f"{name}: {len(crate_files(crate))} files, {checked} match")
    if not generator:
        print("regeneration skipped: set ULTRASTATE_GENERATOR to the generator binary to compare "
              "each crate with a fresh generation")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
