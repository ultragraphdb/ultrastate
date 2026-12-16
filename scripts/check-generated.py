#!/usr/bin/env python3
# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0
"""Check the generated crates under examples/: each folder examples/**/out/<name>/ whose
Cargo.toml carries the generated-code header.

    scripts/check-generated.py      # check every generated file against the hash in its
                                    # header; regenerate and compare too if
                                    # ULTRASTATE_GENERATOR names the generator binary
    scripts/check-generated.py examples/paxos/paxos_single
                                    # the same for the crates below these folders alone

The hash check needs nothing but Python. A file whose code no longer matches the SHA-256 on its
`Content:` line was edited by hand, and a file under src/ or tests/ without the header was not
generated.

The regeneration runs each `Command:` line (from the crates' Cargo.toml) once from the
repository's root, with its flags and the file name of its configuration, but with the folders the
nearest `config.path` above the crates names, so a move needs no regeneration. It writes into a
temporary folder beside the crates' folder and compares each crate the command wrote file by file
with the committed one: a difference means the
specification, the model or the generator changed and nobody regenerated. One command may write several crates, such as a core
and its check crate (`--check_crate`); a crate it writes that is not committed is a problem too.
Without ULTRASTATE_GENERATOR it is skipped, and the script says so.

Exits 1 if any check fails, or if a folder named holds no generated crate.
"""
import hashlib
import os
import pathlib
import subprocess
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
sys.dont_write_bytecode = True
sys.path.insert(0, str(ROOT / "scripts"))
import spec_paths  # noqa: E402

MARK = "GENERATED CODE. DO NOT EDIT"


def is_comment(line):
    return line in ("//", "#") or line.startswith("// ") or line.startswith("# ")


def split_header(text):
    """The header lines and the code below them, as the generator splits a file: the header is
    the leading comment lines, and the blank lines after it belong to neither."""
    lines = text.split("\n")
    if lines and lines[-1] == "":
        lines.pop()
    header = []
    for line in lines:
        if not is_comment(line):
            break
        header.append(line)
    body = lines[len(header):]
    while body and body[0] == "":
        body.pop(0)
    return header, "\n".join(body) + "\n"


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


def generated_crates(folders=()):
    """Each generated crate's folder, from its Cargo.toml's header: those below `folders`, paths
    from the repository's root, or every one without them."""
    below = [(ROOT / folder).resolve() for folder in folders]
    crates = []
    for manifest in sorted(ROOT.glob("examples/**/out/*/Cargo.toml")):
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
    """Problems with the crate's files as committed: no header, or code that differs from its hash."""
    problems = []
    for rel in crate_files(crate):
        text = (crate / rel).read_text(encoding="utf-8")
        header, body = split_header(text)
        if not any(MARK in line for line in header):
            problems.append(f"{rel}: not generated")
            continue
        recorded = recorded_hash(header)
        actual = hashlib.sha256(body.encode("utf-8")).hexdigest()
        if recorded != actual:
            problems.append(f"{rel}: edited by hand (recorded {recorded}, actual {actual})")
    return problems


def hashes(crate):
    """Each file of the crate, relative, with the hash its header records."""
    return {rel: recorded_hash(split_header((crate / rel).read_text(encoding="utf-8"))[0])
            for rel in crate_files(crate)}


def command_of(crate):
    """The crate's recorded command, or None."""
    header, _ = split_header((crate / "Cargo.toml").read_text(encoding="utf-8"))
    return field(header, "Command")


def compare(committed, fresh):
    """Problems found by comparing the committed crate with its fresh generation."""
    if not fresh.is_dir():
        return [f"the generator wrote no crate {committed.name}"]
    old, new = hashes(committed), hashes(fresh)
    problems = []
    for rel in sorted(set(old) | set(new)):
        if rel not in new:
            problems.append(f"{rel}: committed, but no longer generated")
        elif rel not in old:
            problems.append(f"{rel}: generated, but not committed")
        elif old[rel] != new[rel]:
            problems.append(f"{rel}: differs from a fresh generation")
    return problems


def check_regenerated(command, crates, generator):
    """Problems found by running `command`, recorded by each of `crates`, into a temporary folder:
    by crate, and for a crate the command writes that is not committed, by its name."""
    args = command.split()
    # gen is ultrastate_codegen's binary.
    if args[0] != "gen":
        return {crate: [f"Cargo.toml: a command for {args[0]}, not gen"] for crate in crates}
    paths = spec_paths.find(crates[0])
    if paths is None:
        return {crate: [f"Cargo.toml: no {spec_paths.FILE} above the crate"] for crate in crates}
    # The last three arguments are the spec folder, the configuration and the out folder; each
    # crate lands in <out>/<name>.
    flags, config = args[1:-3], paths["config"] / pathlib.PurePath(args[-2]).name
    with tempfile.TemporaryDirectory(dir=crates[0].parent.parent, prefix=".check-generated-") as tmp:
        run = subprocess.run([generator, *flags, paths["spec"], config, tmp], cwd=ROOT,
                             capture_output=True, text=True)
        if run.returncode != 0:
            return {crate: [f"the generator failed:\n{run.stderr.strip()}"] for crate in crates}
        problems = {crate: compare(crate, pathlib.Path(tmp) / crate.name) for crate in crates}
        out = crates[0].parent
        committed = {crate.resolve() for crate in generated_crates()}
        for fresh in sorted(pathlib.Path(tmp).iterdir()):
            if (out / fresh.name).resolve() not in committed:
                problems[out / fresh.name] = ["generated, but not committed"]
    return problems


def main():
    folders = sys.argv[1:]
    empty = [folder for folder in folders if not generated_crates([folder])]
    if empty:
        print(f"no generated crates under {', '.join(empty)}")
        return 1
    crates = generated_crates(folders)
    if not crates:
        print("no generated crates under examples/")
        return 0
    generator = os.environ.get("ULTRASTATE_GENERATOR")
    problems = {crate: check_hashes(crate) for crate in crates}
    if generator:
        by_command = {}
        for crate in crates:
            command = command_of(crate)
            if command:
                by_command.setdefault(command, []).append(crate)
            else:
                problems[crate].append("Cargo.toml: no Command: line to regenerate from")
        for command, group in by_command.items():
            for crate, found in check_regenerated(command, group, generator).items():
                problems.setdefault(crate, []).extend(found)
    failed = False
    for crate, found in problems.items():
        name = crate.relative_to(ROOT)
        for problem in found:
            print(f"{name}/{problem}" if crate.is_dir() else f"{name}: {problem}")
        failed |= bool(found)
        if not found:
            checked = "hashes and regeneration" if generator else "hashes"
            print(f"{name}: {len(crate_files(crate))} files, {checked} match")
    if not generator:
        print("regeneration skipped: set ULTRASTATE_GENERATOR to the generator binary to compare "
              "each crate with a fresh generation")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
