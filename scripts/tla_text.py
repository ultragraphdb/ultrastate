# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0
"""What a TLA+ module states, read from its text: the modules it extends and instantiates, its
theorems' names and its assumptions.

`module` gives a module's text without its comments and the contents of its strings, and refuses a
file whose text it could read otherwise than tlapm does; the other functions take its result.
"""
import re

UNIT = re.compile(r"""
    \b(?:THEOREM|LEMMA|PROPOSITION|COROLLARY|ASSUME|ASSUMPTION|AXIOM|CONSTANTS?|VARIABLES?
       |RECURSIVE|LOCAL|INSTANCE)\b
    | ^-{4,} | ^={4,}
    | ^\w+\s*(?:\([^()]*(?:\([^()]*\)[^()]*)*\))?\s*==(?!=)""", re.MULTILINE | re.VERBOSE)


HEADER = re.compile(r"\s*-{4,}[ \t]*MODULE[ \t]+\w+[ \t]*-{4,}")
END = re.compile(r"^={4,}.*$", re.MULTILINE)


def module(text):
    """The text of the one module in the file `text`, stripped, and what forbids reading it.

    tlapm skips what stands before the header and after the end, and reads a `(*{` comment as an
    instruction to a prover, so a file with any of these is refused."""
    problems = []
    header = HEADER.match(text)
    if not header:
        problems.append("text before the module's header")
    if "(*{" in text:
        problems.append("a prover's instruction `(*{`")
    code = strip(text[header.end():] if header else text)
    end = END.search(code)
    if not end:
        problems.append("no end of the module")
    elif code[end.end():].strip():
        problems.append("text after the module's end")
    code = code[:end.start()] if end else code
    if re.search(r"-{4,}\s*MODULE\b", code):
        problems.append("a module inside the module")
    if re.search(r"\bAXIOM\b", code):
        problems.append("an AXIOM, which tla-rs does not evaluate; write ASSUME")
    if any(re.search(r"\bLET\b", text) for text in assumptions(code)):
        problems.append("an assumption with LET")
    return code, problems


def strip(text):
    """`text` with each comment, which may nest, as a space and every string emptied. Line breaks
    stay."""
    out, depth, i = [], 0, 0
    while i < len(text):
        pair = text[i:i + 2]
        if pair == "(*":
            out.append(" ")
            depth, i = depth + 1, i + 2
        elif depth and pair == "*)":
            depth, i = depth - 1, i + 2
        elif depth:
            out.append("\n" if text[i] == "\n" else "")
            i += 1
        elif pair == "\\*":
            end = text.find("\n", i)
            i = len(text) if end < 0 else end
        elif text[i] == '"':
            end = re.compile(r'(?:[^"\\\n]|\\.)*"?').match(text, i + 1).end()
            out.append('""')
            i = end
        else:
            out.append(text[i])
            i += 1
    return "".join(out)


def extended(code):
    """The modules the module extends."""
    return {name for names in re.findall(r"\bEXTENDS\s+(\w+(?:\s*,\s*\w+)*)", code)
            for name in re.split(r"\s*,\s*", names)}


def instantiated(code):
    """The modules the module instantiates."""
    return set(re.findall(r"\bINSTANCE\s+(\w+)", code))


def theorems(code):
    """The names of the theorems the module states. A theorem without a name cannot be cited."""
    return set(re.findall(r"\b(?:THEOREM|LEMMA|PROPOSITION|COROLLARY)\s+(\w+)\s*==", code))


def names(code):
    """Every name in the module; of a qualified name such as `V!Safe`, each part."""
    return set(re.findall(r"\b\w*[A-Za-z]\w*\b", code))


def assumptions(code):
    """The module's assumptions, each from its keyword's end to the next unit, with single spaces.

    An `ASSUME` that a `PROVE` follows belongs to a theorem or a proof step and is none."""
    openings = []
    for match in re.finditer(r"\b(ASSUME|ASSUMPTION|AXIOM|PROVE)\b", code):
        if match.group(1) != "PROVE":
            openings.append(match)
            continue
        paired = [i for i, opening in enumerate(openings) if opening.group(1) == "ASSUME"]
        if paired:
            del openings[paired[-1]]
    found = []
    for match in openings:
        start = match.end()
        own_name = re.compile(r"\s*\w+\s*==(?!=)").match(code, start)
        following = UNIT.search(code, own_name.end() if own_name else start)
        body = code[start:following.start() if following else len(code)]
        found.append(" ".join(body.split()))
    return found
