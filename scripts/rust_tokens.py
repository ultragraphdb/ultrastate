# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0
"""The tokens of a generated Rust file, without what `rustfmt` chooses by the length of a line.

    tokens(text)    a list of (token, line)

Comments, documentation included, and layout are no tokens. `rustfmt` adds a comma before a closing
bracket and braces around the one expression of a match arm or a closure when it breaks a line, so
neither is a token.
"""
import re

TOKEN = re.compile(r"""
      (?P<space>\s+|//[^\n]*)
    | (?P<block>/\*)
    | (?P<string>[bc]?"(?:[^"\\]|\\.)*")
    | (?P<raw>[bc]?r\#*")
    | (?P<char>b?'(?:[^'\\\n]|\\[^\n]+?)')
    | (?P<number>0[xob][0-9a-fA-F_]+\w*|[0-9][0-9_]*(?:[a-z]\w*)?)
    | (?P<word>'?[A-Za-z_]\w*)
    | (?P<mark>=>|\S)""", re.VERBOSE | re.DOTALL)
OPEN, CLOSE = {"(": ")", "[": "]", "{": "}"}, {")", "]", "}"}


def tokens(text):
    """The tokens of the Rust source `text`, each with its line; ValueError for a block comment or a
    raw string, which generated code does not hold."""
    found, at, line = [], 0, 1
    while at < len(text):
        match = TOKEN.match(text, at)
        if match.lastgroup in ("block", "raw"):
            raise ValueError(f"line {line}: `{match.group()}`, which generated code does not hold")
        if match.lastgroup != "space":
            found.append((match.group(), line))
        line += match.group().count("\n")
        at = match.end()
    return without_commas(without_braces(found))


def closing(found, start):
    """The index of the bracket that closes the one at `start`, and whether what stands between them
    is one expression: no statement ends there, and it is not empty."""
    depth, single = 0, True
    for i in range(start, len(found)):
        token = found[i][0]
        if token in OPEN:
            depth += 1
        elif token in CLOSE:
            depth -= 1
            if depth == 0:
                return i, single and i > start + 1
        elif token == ";" and depth == 1:
            single = False
    raise ValueError(f"line {found[start][1]}: a bracket that nothing closes")


def without_braces(found):
    """`found` without the braces around the one expression of a match arm or a closure; an arm then
    ends with a comma, as one without braces does."""
    out, dropped = [], {}
    for i, (token, line) in enumerate(found):
        if i in dropped:
            if dropped[i] and i + 1 < len(found) and found[i + 1][0] != ",":
                out.append((",", line))
            continue
        before = found[i - 1][0] if i else ""
        if token == "{" and before in ("=>", "|"):
            end, single = closing(found, i)
            if single:
                dropped[end] = before == "=>"
                continue
        out.append((token, line))
    return out


def without_commas(found):
    """`found` without each comma before a closing bracket."""
    return [entry for i, entry in enumerate(found)
            if not (entry[0] == "," and i + 1 < len(found) and found[i + 1][0] in CLOSE)]
