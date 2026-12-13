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

The hash check needs nothing but Python. A file whose code no longer matches the SHA-256 on its
`Content:` line was edited by hand, and a file under src/ without the header was not generated.

The regeneration replays each crate's `Command:` line (from its Cargo.toml) from the
repository's root, writing into a temporary folder, and compares the two crates file by file:
a difference means the specification, the model or the generator changed and nobody
regenerated. Without ULTRASTATE_GENERATOR it is skipped, and the script says so.

Exits 1 if any check fails.
"""
import hashlib
import os
import pathlib
import subprocess
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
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


def generated_crates():
    """Each generated crate's folder, from its Cargo.toml's header."""
    crates = []
    for manifest in sorted(ROOT.glob("examples/**/out/*/Cargo.toml")):
        if MARK in manifest.read_text(encoding="utf-8"):
            crates.append(manifest.parent)
    return crates


def crate_files(crate):
    """The crate's manifest and every file under src/, as paths relative to the crate."""
    files = [pathlib.Path("Cargo.toml")]
    files += sorted(p.relative_to(crate) for p in (crate / "src").rglob("*") if p.is_file())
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


def check_regenerated(crate, generator):
    """Problems found by regenerating the crate with its recorded command into a temporary folder."""
    header, _ = split_header((crate / "Cargo.toml").read_text(encoding="utf-8"))
    command = field(header, "Command")
    if not command:
        return ["Cargo.toml: no Command: line to regenerate from"]
    args = command.split()
    # gen is ultrastate_codegen's binary; gen2, the spike's, wrote the crates before it.
    if args[0] not in ("gen", "gen2"):
        return [f"Cargo.toml: a command for {args[0]}, not gen"]
    with tempfile.TemporaryDirectory() as tmp:
        # The last argument is the out folder; the crate lands in <out>/<name>.
        run = subprocess.run([generator, *args[1:-1], tmp], cwd=ROOT, capture_output=True, text=True)
        if run.returncode != 0:
            return [f"the generator failed:\n{run.stderr.strip()}"]
        fresh = pathlib.Path(tmp) / crate.name
        if not fresh.is_dir():
            return [f"the generator wrote no crate {crate.name}"]
        committed, regenerated = hashes(crate), hashes(fresh)
    problems = []
    for rel in sorted(set(committed) | set(regenerated)):
        if rel not in regenerated:
            problems.append(f"{rel}: committed, but no longer generated")
        elif rel not in committed:
            problems.append(f"{rel}: generated, but not committed")
        elif committed[rel] != regenerated[rel]:
            problems.append(f"{rel}: differs from a fresh generation")
    return problems


def main():
    crates = generated_crates()
    if not crates:
        print("no generated crates under examples/")
        return 0
    generator = os.environ.get("ULTRASTATE_GENERATOR")
    failed = False
    for crate in crates:
        name = crate.relative_to(ROOT)
        problems = check_hashes(crate)
        if generator:
            problems += check_regenerated(crate, generator)
        for problem in problems:
            print(f"{name}/{problem}")
        failed |= bool(problems)
        if not problems:
            checked = "hashes and regeneration" if generator else "hashes"
            print(f"{name}: {len(crate_files(crate))} files, {checked} match")
    if not generator:
        print("regeneration skipped: set ULTRASTATE_GENERATOR to the generator binary to compare "
              "each crate with a fresh generation")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
