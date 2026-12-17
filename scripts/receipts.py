# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0
"""The text of receipts and proof records: what one names, the hash of its own text, and the hashes
of the files in the checkout to compare with.

A receipt names each thing it depends on in a line

    - <kind> `<name>`: `<value>`

where the kind is one of KINDS. Its last line is `Content: <sha256>`, over every byte above that
line. The templates in crates/ultrastate_codegen/templates/check write the same form in Rust.

Nothing here reads git, builds or checks: the functions read files and compare text.
"""
import hashlib
import os
import pathlib
import re

import tla_text

ROOT = pathlib.Path(__file__).resolve().parent.parent
REFUSED = "conformance/refused"
# The lists of the errors the checks refuse: those of the receipts and explorations, of the proof
# gate and of the conformance gate, as a receipt names them.
CHECKS, PROOFS, GATE = (f"{REFUSED}/{name}.txt" for name in ("checks", "proofs", "gate"))

# What a receipt names: a file of the specification, the core of a crate, a file of a proof, a row
# of conformance/expected.tsv, the version of a tool, and a list of refused errors.
CONFIGURATION, MODULE, CORE, PROOF, ROW, VERSION, ERRORS = KINDS = (
    "Configuration", "Module", "Core", "Proof", "Row", "Version", "Refused errors")
NAMED = re.compile(rf"^- ({'|'.join(KINDS)}) `([^`]+)`: `([^`]+)`$", re.MULTILINE)
CONTENT = "Content: "
SEALED = re.compile(rf"(?:\A|(?<=\n)){CONTENT}([0-9a-f]{{64}})\n\Z")

# The modules tla-rs holds itself: it takes none of them from a folder.
STANDARD = {"Bags", "FiniteSets", "Integers", "Json", "Naturals", "Randomization", "RealTime",
            "Reals", "Sequences", "TLC", "TLCExt", "Toolbox", "_Possible"}


def sha256(data):
    """The SHA-256 of the bytes or the text `data`, in hexadecimal."""
    return hashlib.sha256(data.encode("utf-8") if isinstance(data, str) else data).hexdigest()


def sha256_of(file):
    """The SHA-256 of the file, as `shasum -a 256` gives it; None without the file."""
    file = pathlib.Path(file)
    return sha256(file.read_bytes()) if file.is_file() else None


def line(kind, name, value):
    """The line that names one thing a receipt depends on."""
    return f"- {kind} `{name}`: `{value}`"


def named(text):
    """What the receipt `text` depends on: each kind, name and value, in order."""
    return NAMED.findall(text)


def sealed(text):
    """`text`, which ends in a line break, with the line of its own hash below it."""
    if not text.endswith("\n"):
        raise ValueError("the text of a receipt ends in a line break")
    return f"{text}{CONTENT}{sha256(text)}\n"


def edited(text):
    """Why the receipt `text` is not as it was written, as a sentence's end; None if it is."""
    match = SEALED.search(text)
    if not match:
        return "its last line holds no SHA-256 of its text"
    if match.group(1) != sha256(text[:match.start()]):
        return "its text does not have the SHA-256 its last line holds"
    return None


def write(file, text):
    """Writes `text` with its own hash to `file`, whole or not at all."""
    file = pathlib.Path(file)
    partial = file.with_name(f"{file.name}.partial")
    partial.write_text(sealed(text), encoding="utf-8")
    os.replace(partial, file)


def differences(text, current):
    """One sentence for each thing the receipt `text` names whose value `current(kind, name)`, that
    of the checkout, is another, or None for a thing the checkout lacks."""
    found = []
    for kind, name, value in named(text):
        now = current(kind, name)
        if now is None:
            found.append(f"{kind} `{name}` is not in the checkout")
        elif now != value:
            found.append(f"{kind} `{name}` differs: the receipt names {value[:12]}, the checkout "
                         f"has {now[:12]}")
    return found


def is_comment(text):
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


def core_sha256(crate):
    """The SHA-256 of the generated crate in the folder `crate`: of one line `<sha256>  <path>` for
    `Cargo.toml` and each file below `src/` and `tests/`, in the order of the paths, each hash that
    of the code below the file's header. None without the crate."""
    crate = pathlib.Path(crate)
    if not (crate / "Cargo.toml").is_file():
        return None
    files = [crate / "Cargo.toml"]
    for folder in ("src", "tests"):
        files += [file for file in (crate / folder).rglob("*") if file.is_file()]
    paths = sorted((file.relative_to(crate).as_posix(), file) for file in files)
    return sha256("".join(f"{sha256(code_of(file.read_text(encoding='utf-8')))}  {path}\n"
                          for path, file in paths))


def library(folder):
    """The TLA+ files below `folder`, in the order tla-rs takes them: the first of a name wins."""
    if folder.is_file():
        return [folder] if folder.suffix == ".tla" else []
    entries = sorted(folder.iterdir()) if folder.is_dir() else []
    return [file for entry in entries for file in library(entry)]


def module_file(name, folders):
    """The file of the module `name` in the first of `folders` that holds one; None without any."""
    return next((file for folder in folders for file in library(pathlib.Path(folder))
                 if file.stem == name), None)


def library_of(paths):
    """The folders in which tla-rs finds the modules of a model, in order, for an example whose
    `config.path` gives `paths`: `TlaModule::library_of` in Rust."""
    return [paths["config"], paths["config"] / "lib", paths["spec"], paths["lib"]]


def modules(root, folders, known=STANDARD):
    """The file of each module the module file `root` reaches, itself first, by name, found in
    `folders`; without those `known`, which the reader of the modules holds itself. ValueError for a
    module that no folder holds."""
    found, waiting = {}, [(root.stem, root)]
    while waiting:
        name, file = waiting.pop(0)
        if name in found:
            continue
        if file is None:
            raise ValueError(f"no module {name} in {', '.join(map(str, folders))}")
        found[name] = file
        code, _ = tla_text.module(file.read_text(encoding="utf-8"))
        reached = tla_text.extended(code) | tla_text.instantiated(code)
        waiting += [(other, module_file(other, folders))
                    for other in sorted(reached - known - set(found))]
    return found


def tla_rs_pin(root=ROOT):
    """The commit of tla-rs that the workspace pins; ValueError unless it is one."""
    cargo = (root / "Cargo.toml").read_text(encoding="utf-8")
    pins = set(re.findall(r'^tla-tools-[\w-]+ = \{[^}\n]*\brev = "([0-9a-f]+)"', cargo, re.MULTILINE))
    if len(pins) != 1:
        raise ValueError(f"Cargo.toml pins {len(pins)} commits of tla-rs, not one")
    return pins.pop()


def tlapm_pin(root=ROOT):
    """The commit of tlapm that scripts/proof-gate.py pins; ValueError without one."""
    gate = (root / "scripts" / "proof-gate.py").read_text(encoding="utf-8")
    match = re.search(r'^TLAPM_REV = "([0-9a-f]+)"$', gate, re.MULTILINE)
    if not match:
        raise ValueError("scripts/proof-gate.py pins no tlapm")
    return match.group(1)


def refused(list_file, root=ROOT):
    """The errors of one of the lists CHECKS, PROOFS and GATE, each as its tab-separated fields.
    Blank lines and lines that start with `#` are skipped."""
    lines = (root / list_file).read_text(encoding="utf-8").split("\n")
    return [tuple(text.split("\t")) for text in lines if text.strip() and text[0] != "#"]
