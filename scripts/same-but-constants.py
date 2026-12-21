#!/usr/bin/env python3
# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0
"""Check that a generated core for production sizes is the core that was checked, but for the sizes.

    ULTRASTATE_GENERATOR=target/debug/gen scripts/same-but-constants.py [--root DIR] CHECKED SHIPPED

CHECKED is the folder of the core that `gen --sizes=<model configuration> --check_crate` wrote, and
SHIPPED that of the core that `gen --sizes=<production configuration>` wrote from the same
specification and model with the same options. DIR is the repository's root, from which the recorded
commands name their files; this one by default.

The script compares the files below src/ token by token, without comments and layout. It accepts

- another integer type in `pub type Int = <type>;`;
- another integer literal, when both are the value of the same integer constant, or of the same
  bound of the same set `a..b` of the specification, or the number of such a set's values, each
  computed from the constants the two cores were generated for.

To know which constant a literal stands for, the script generates a third core into a temporary
folder, at sizes that give all these values different numbers. So the literals 3 and 65536 are refused
where the third core has the literal of another constant, even when that constant is 3 in the model
too.

Anything else is a difference: the script names the file and the lines, and exits with 1. It does not
show that the two cores are the generator's output for their configurations: check-generated.py does.
"""
import argparse
import os
import pathlib
import re
import subprocess
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
sys.dont_write_bytecode = True
sys.path.insert(0, str(ROOT / "scripts"))
import rust_tokens  # noqa: E402
import tla_text  # noqa: E402

SIZES = "--sizes="
NAME = "--folder_out_name="
SKIP = "--skip_obligations"
# The options that do not change the core's code.
ASIDE = (SIZES, NAME, SKIP, "--obligation_budget=", "--check_crate")
INTEGERS = {f"{sign}{bits}" for sign in "iu" for bits in (8, 16, 32, 64)}
# How many sizes for the third core are tried.
TRIES = 100


class Refused(Exception):
    """Why the two cores are not the same but for the sizes."""


class Core:
    """A generated core: its recorded command, constants and code."""

    def __init__(self, folder):
        self.folder = folder
        manifest = folder / "Cargo.toml"
        if not manifest.is_file():
            raise Refused(f"{folder} holds no Cargo.toml")
        header = {}
        for line in manifest.read_text(encoding="utf-8").split("\n"):
            if not line.startswith("#"):
                break
            name, colon, value = line.lstrip("# ").partition(":")
            if colon:
                header.setdefault(name, value.strip())
        command = header.get("Command", "").split()
        if len(command) < 4 or command[0] != "gen":
            raise Refused(f"{manifest} records no command of gen")
        self.flags, (self.spec, self.config, _) = command[1:-3], command[-3:]
        self.model = header.get("Model", "")
        if "Sizes" not in header:
            raise Refused(f"{folder} was generated without --sizes")
        self.sizes = header["Sizes"]
        self.files = {file.relative_to(folder): file for file in sorted(folder.rglob("src/**/*.rs"))}

    def options(self):
        """The options that decide the core's code."""
        return sorted(flag for flag in self.flags if not flag.startswith(ASIDE))

    def tokens(self, name):
        try:
            return rust_tokens.tokens(self.files[name].read_text(encoding="utf-8"))
        except ValueError as error:
            raise Refused(f"{self.files[name]}: {error}") from None


def integers(line):
    """The integer constants of a header's line `A = 1, B = {x}, C = 2`, by name."""
    return {name: int(value) for name, value in re.findall(r"(\w+) = (-?\d+)(?=,|$)", line)}


class Expression:
    """Arithmetic over constants, read from the tokens of a module: the value of each expression is
    its value at each of the three cores' constants."""

    def __init__(self, tokens, constants):
        self.tokens, self.constants = tokens, constants

    def at(self, i):
        return self.tokens[i] if i < len(self.tokens) else ""

    def sum(self, i):
        """The value of the sum at `i` and the index after it; None without one."""
        left = self.product(i)
        while left and self.at(left[1]) in ("+", "-"):
            right = self.product(left[1] + 1)
            if not right:
                break
            sign = 1 if self.at(left[1]) == "+" else -1
            left = (tuple(a + sign * b for a, b in zip(left[0], right[0])), right[1])
        return left

    def product(self, i):
        left = self.atom(i)
        while left and self.at(left[1]) == "*":
            right = self.atom(left[1] + 1)
            if not right:
                break
            left = (tuple(a * b for a, b in zip(left[0], right[0])), right[1])
        return left

    def atom(self, i):
        token = self.at(i)
        if token.isdigit():
            return (int(token),) * 3, i + 1
        if token in self.constants:
            return self.constants[token], i + 1
        if token == "-":
            found = self.product(i + 1)
            return found and (tuple(-v for v in found[0]), found[1])
        if token == "(":
            found = self.sum(i + 1)
            return (found[0], found[1] + 1) if found and self.at(found[1]) == ")" else None
        return None


def quantities(modules, constants):
    """What a literal may stand for: the values, at each of the three cores' constants, of each
    constant, of both bounds of each `a..b` over constants in `modules`, and the number of its
    values."""
    found = set(constants.values())
    for module in modules:
        tokens = re.findall(r"\.\.|\w+|\S", module)
        read = Expression(tokens, constants)
        for i in (i for i, token in enumerate(tokens) if token == ".."):
            starts = (read.sum(start) for start in range(max(0, i - 64), i))
            low = next((value for value, end in filter(None, starts) if end == i), None)
            high = read.sum(i + 1)
            if low and high:
                count = tuple(b - a + 1 for a, b in zip(low, high[0]))
                found |= {low, high[0], count}
    return found


def third_sizes(shipped, attempt):
    """Sizes for the third core: as many different numbers, in the order of those of `shipped`."""
    ordered = sorted(shipped, key=lambda name: (shipped[name], name))
    negative = sum(shipped[name] < 0 for name in ordered)
    numbers, value = [], 0
    for i in range(len(ordered)):
        value = 2 * value + 1009 + 97 * attempt + i
        numbers.append(value)
    below = [-number for number in reversed(numbers[:negative])]
    return dict(zip(ordered, below + numbers[:len(ordered) - negative]))


def told_apart(modules, checked, shipped):
    """Sizes at which each number belongs to values that agree in both cores, and those values by the
    number."""
    for attempt in range(TRIES):
        third = third_sizes(shipped, attempt)
        constants = {name: (checked[name], shipped[name], third[name]) for name in shipped}
        by_number, distinct = {}, True
        for a, b, number in quantities(modules, constants):
            distinct &= by_number.setdefault(number, (a, b)) == (a, b)
        if distinct:
            return third, by_number
    raise Refused(f"no sizes tell the constants {', '.join(shipped)} apart")


def generate_third(core, sizes, root, generator, folder):
    """The core that the command of `core` writes at `sizes`, below `folder`."""
    file = folder / "Third.cfg"
    lines = "".join(f"  {name} = {value}\n" for name, value in sizes.items())
    file.write_text(f"CONSTANTS\n{lines}", encoding="utf-8")
    flags = [flag for flag in core.flags if not flag.startswith(ASIDE)]
    run = subprocess.run(
        [generator, *flags, SKIP, f"{SIZES}{file}", f"{NAME}third", core.spec, core.config, folder],
        cwd=root, capture_output=True, text=True)
    if run.returncode != 0:
        said = ", ".join(f"{name} = {value}" for name, value in sizes.items())
        raise Refused(f"the generator failed at {said}:\n{run.stderr.strip()}")
    return Core(folder / "third")


def literal(token):
    """The number and the suffix of an integer literal; None for another token."""
    match = re.fullmatch(r"([0-9][0-9_]*)([a-z]\w*)?", token)
    return match and (int(match.group(1).replace("_", "")), match.group(2) or "")


def is_negated(tokens, i):
    """Whether the literal at `i` follows a minus sign that subtracts from nothing."""
    if i == 0 or tokens[i - 1][0] != "-":
        return False
    before = tokens[i - 2][0] if i > 1 else ""
    return not (re.fullmatch(r"\w+", before) and before != "return" or before in (")", "]", "}"))


def compare(streams, by_number):
    """The first place at which the token streams of one file of the three cores differ in more than
    a size: its index and what is wrong there; None without one. And how many literals a size
    gives."""
    checked, shipped, third = streams
    sized = 0
    for i in range(max(map(len, streams))):
        a, b, c = (stream[i][0] if i < len(stream) else "" for stream in streams)
        if a == b == c:
            continue
        if ([t[0] for t in checked[max(0, i - 3):i]] == ["type", "Int", "="]
                and {a, b, c} <= INTEGERS):
            continue
        numbers = [literal(token) for token in (a, b, c)]
        if not all(numbers) or len({suffix for _, suffix in numbers}) > 1:
            if a != b:
                return (i, f"`{a}` in one and `{b}` in the other"), sized
            return (i, f"`{a}` in both, but `{c}` in the core generated at other sizes"), sized
        negated = {is_negated(stream, i) for stream in streams}
        sign = -1 if negated == {True} else 1
        given = by_number.get(sign * numbers[2][0])
        if len(negated) > 1 or given is None:
            return (i, f"the literals {a} and {b}, which no constant and no bound gives"), sized
        if given != (sign * numbers[0][0], sign * numbers[1][0]):
            return (i, f"the literals {a} and {b}, where the sizes give {given[0]} and "
                       f"{given[1]}"), sized
        sized += 1
    return None, sized


def shown(path, root):
    """`path` from the root, when it lies below it."""
    return path.relative_to(root) if path.is_relative_to(root) else path


def line_of(stream, i):
    """The line of the token `i` of `stream`, or of the last one."""
    return stream[min(i, len(stream) - 1)][1] if stream else 1


def check(checked, shipped, root, generator):
    """The differences between the cores `checked` and `shipped`, a sentence each, and how many
    literals a size gives; Refused when they are no pair to compare."""
    if checked.sizes != checked.model:
        raise Refused(f"{checked.folder} was generated for {checked.sizes}, not for its model's "
                      f"{checked.model}")
    if (checked.spec, checked.config) != (shipped.spec, shipped.config):
        raise Refused(f"the cores are of {checked.spec} with {checked.config} and of "
                      f"{shipped.spec} with {shipped.config}")
    if checked.model != shipped.model:
        raise Refused(f"the cores are of the models {checked.model} and {shipped.model}")
    if checked.options() != shipped.options():
        raise Refused(f"the cores were generated with the options {checked.options()} and "
                      f"{shipped.options()}")
    small, large = integers(checked.sizes), integers(shipped.sizes)
    if not small or small.keys() != large.keys():
        raise Refused(f"the cores hold the constants {checked.sizes} and {shipped.sizes}")
    modules = [tla_text.strip(file.read_text(encoding="utf-8"))
               for file in sorted((root / shipped.spec).rglob("*.tla"))]
    third_constants, by_number = told_apart(modules, small, large)
    found, sized = [], 0
    with tempfile.TemporaryDirectory(prefix="same-but-constants-") as tmp:
        third = generate_third(shipped, third_constants, root, generator, pathlib.Path(tmp))
        for name in sorted(checked.files.keys() | shipped.files.keys() | third.files.keys()):
            missing = [core.folder for core in (checked, shipped, third) if name not in core.files]
            if missing:
                found.append(f"{name}: not in {shown(missing[0], root)}")
                continue
            streams = [core.tokens(name) for core in (checked, shipped, third)]
            difference, literals = compare(streams, by_number)
            sized += literals
            if difference:
                i, what = difference
                at, other = (f"{shown(core.files[name], root)}:{line_of(stream, i)}"
                             for core, stream in zip((checked, shipped), streams))
                found.append(f"{at} and {other}: {what}")
    return found, sized


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--root", type=pathlib.Path, default=ROOT,
                        help="the repository of the two cores; this one by default")
    parser.add_argument("checked", type=pathlib.Path, help="the folder of the checked core")
    parser.add_argument("shipped", type=pathlib.Path, help="the folder of the shipped core")
    args = parser.parse_args()
    generator = os.environ.get("ULTRASTATE_GENERATOR")
    if not generator:
        print("set ULTRASTATE_GENERATOR to the generator binary")
        return 1
    root = args.root.resolve()
    try:
        checked, shipped = (Core(root / folder) for folder in (args.checked, args.shipped))
        found, sized = check(checked, shipped, root, pathlib.Path(generator).resolve())
    except Refused as refused:
        print(refused)
        return 1
    if found:
        print("\n".join(found))
        return 1
    print(f"{args.checked} and {args.shipped}: {len(checked.files)} files, the same but for "
          f"{sized} literals that the sizes give")
    return 0


if __name__ == "__main__":
    sys.exit(main())
