# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0

"""Type-driven search for invariants, from the TLA+ text alone.

Reads the record definitions and TypeOK of a specification, generates every
candidate of two generic shapes whose positions agree in declared type, and
has tla-rs check each candidate on the model's size. Prints the survivors.
"""
import itertools, re, subprocess, sys, pathlib, shutil

spec_dir, tla_rs, work = map(pathlib.Path, sys.argv[1:4])
module, cfg_name = sys.argv[4], sys.argv[5]
text = "\n".join(p.read_text() for p in sorted(spec_dir.glob("*.tla")))
text_nc = re.sub(r"\\\*[^\n]*", "", text)                     # drop line comments

def split_top(s, sep=","):
    out, depth, cur = [], 0, ""
    for ch in s:
        depth += ch in "[({"; depth -= ch in "])}"
        if ch == sep and depth == 0: out.append(cur); cur = ""
        else: cur += ch
    return out + [cur]

# Records: Name == [f : T, ...]
records = {}
for name, body in re.findall(r"^(\w+)\s*==\s*\[([^\]]*:[^\]]*)\]", text_nc, re.M | re.S):
    fields = {}
    for part in split_top(body):
        if ":" in part:
            f, t = part.split(":", 1)
            fields[f.strip()] = " ".join(t.split())
    if fields: records[name] = fields

# TypeOK conjuncts: v \in [D -> R], v \subseteq A \X B ..., v \subseteq R
typeok = re.search(r"TypeOK\s*==(.*?)\n\s*\n", text_nc, re.S).group(1)
funcs, sets = {}, {}
for v, d, r in re.findall(r"(\w+)\s*\\in\s*\[(\w+)\s*->\s*(\w+)\]", typeok): funcs[v] = (d, r)
for v, t in re.findall(r"(\w+)\s*\\subseteq\s*([\w \\X]+)", typeok):
    sets[v] = [x.strip() for x in t.split("\\X")]

def atoms(fields):
    """Fields usable in a tuple: those whose declared type is one named set."""
    return {f: t for f, t in fields.items() if re.fullmatch(r"\w+", t) and t not in ("BOOLEAN",)}

cands = []
# Shape 1: \A x \in S : \E ... : <<...>> \in H, S a set of records, H a set of tuples.
for s, st in sets.items():
    if len(st) != 1 or st[0] not in records: continue
    fs = atoms(records[st[0]])
    for h, ht in sets.items():
        if h == s or len(ht) < 2: continue
        choices = [[f"x.{f}" for f, t in fs.items() if t == ty] + [None] for ty in ht]
        for pick in itertools.product(*choices):
            if all(p is None for p in pick): continue
            qs = [f"q{i}" for i, p in enumerate(pick) if p is None]
            tup = ", ".join(p if p is not None else f"q{i}" for i, p in enumerate(pick))
            body = f"<<{tup}>> \\in {h}"
            if qs: body = "\\E " + ", ".join(f"{q} \\in {ht[int(q[1:])]}" for q in qs) + " : " + body
            cands.append(f"\\A x \\in {s} : {body}")
# Shape 2: \A p \in D : F[p].b => <<...>> \in H, F a function to records, b a BOOLEAN field.
for fn, (dom, rng) in funcs.items():
    rf = records.get(rng, {})
    fs = atoms(rf)
    for b in [f for f, t in rf.items() if t == "BOOLEAN"]:
        for h, ht in sets.items():
            if len(ht) < 2: continue
            choices = [[f"{fn}[p].{f}" for f, t in fs.items() if t == ty] + (["p"] if ty == dom else []) for ty in ht]
            for pick in itertools.product(*choices):
                cands.append(f"\\A p \\in {dom} : {fn}[p].{b} => <<{', '.join(pick)}>> \\in {h}")

# Shape 3: \A p \in D : F[p].f = p, f a field whose declared type is D.
for fn, (dom, rng) in funcs.items():
    for f, t in records.get(rng, {}).items():
        if t == dom: cands.append(f"\\A p \\in {dom} : {fn}[p].{f} = p")

print(f"records {sorted(records)}; functions {funcs}; sets {sets}")
print(f"{len(cands)} candidates")
work.mkdir(parents=True, exist_ok=True)
for p in list(spec_dir.glob("*.tla")) + list(spec_dir.glob("lib/*.tla")): shutil.copy(p, work / p.name)
cfg_consts = (spec_dir / "config" / cfg_name).read_text().split("SPECIFICATION")[0]
survivors = []
for i, c in enumerate(cands):
    (work / "Search.tla").write_text(f"---- MODULE Search ----\nEXTENDS {module}\nCand == {c}\n====\n")
    (work / "Search.cfg").write_text(cfg_consts + "SPECIFICATION Spec\nINVARIANT Cand\nCHECK_DEADLOCK FALSE\n")
    r = subprocess.run([str(tla_rs), "Search.tla", "--config", "Search.cfg", "--workers", "1"],
                       cwd=work, capture_output=True, text=True, timeout=600)
    ok = r.returncode == 0
    print(f"{'HOLDS ' if ok else 'fails '} {c}")
    if ok: survivors.append(c)
print(f"\n{len(survivors)} of {len(cands)} hold on the model:")
for c in survivors: print("  ", c)
(work.parent / "survivors.txt").write_text("\n".join(survivors) + "\n")
