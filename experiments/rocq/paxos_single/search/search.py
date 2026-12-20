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


# ---- Shapes added for the second specification; each is driven by declared types only. ----
# Tags of a union of records: Name == [tag : {"A"}, ...] \cup [tag : {"B"}, ...]
tags = {}
for name, body in re.findall(r"^(\w+)\s*==\s*(\[.*?)(?=^\w+\s*==|\Z)", text_nc, re.M | re.S):
    ts = re.findall(r'tag\s*:\s*\{([^}]*)\}', body)
    vals = [v.strip() for t in ts for v in t.split(",")]
    if len(vals) > 1: tags[name] = vals
# Initial values of a record's fields, from InitNode(p) == [f |-> v, ...]
init = dict((f, v.strip()) for f, v in re.findall(r"(\w+)\s*\|->\s*([^,\]]+)", re.search(r"InitNode\(\w+\)\s*==\s*\[(.*?)\]", text_nc, re.S).group(1)))

# Shape 1t: shape 1 with the guard x.tag = T, for each tag T of the set's union type.
for s_, st in sets.items():
    if len(st) != 1 or st[0] not in tags: continue
    fs = atoms(records[st[0]])
    for tg in tags[st[0]]:
        for h, ht in sets.items():
            if h == s_ or len(ht) < 2: continue
            choices = [[f"x.{f}" for f, t in fs.items() if t == ty] for ty in ht]
            for pick in itertools.product(*choices):
                cands.append(f"\\A x \\in {s_} : x.tag = {tg} => <<{', '.join(pick)}>> \\in {h}")
# Shape 2i: shape 2 with the guard "field differs from its initial value", for each atom field.
for fn, (dom, rng) in funcs.items():
    rf = records.get(rng, {}); fs = atoms(rf)
    for g in [f for f in fs if f in init and init[f] not in ("p",) and f != "me"]:
        for h, ht in sets.items():
            if len(ht) < 2: continue
            choices = [[f"{fn}[p].{f}" for f, t in fs.items() if t == ty] + (["p"] if ty == dom else []) for ty in ht]
            for pick in itertools.product(*choices):
                cands.append(f"\\A p \\in {dom} : {fn}[p].{g} # {init[g]} => <<{', '.join(pick)}>> \\in {h}")
# Shape 4: \A p \in D : \A q \in F[p].S : [q = p \/] <<...q...>> \in H, S a field of type SUBSET D.
for fn, (dom, rng) in funcs.items():
    rf = records.get(rng, {}); fs = atoms(rf)
    for sf in [f for f, t in rf.items() if t == f"SUBSET {dom}"]:
        for h, ht in sets.items():
            if len(ht) < 2: continue
            choices = [[f"{fn}[p].{f}" for f, t in fs.items() if t == ty] + (["p", "q"] if ty == dom else []) for ty in ht]
            for pick in itertools.product(*choices):
                if "q" not in pick: continue
                tup = f"<<{', '.join(pick)}>> \\in {h}"
                cands.append(f"\\A p \\in {dom} : \\A q \\in {fn}[p].{sf} : {tup}")
                cands.append(f"\\A p \\in {dom} : \\A q \\in {fn}[p].{sf} : q = p \\/ {tup}")

print(f"records {sorted(records)}; tags {tags}; init {init}")
print(f"{len(cands)} candidates")
work.mkdir(parents=True, exist_ok=True)
cfg_consts = (spec_dir / "config" / cfg_name).read_text().split("SPECIFICATION")[0]
import concurrent.futures as cf
here = pathlib.Path(__file__).resolve().parent
def check(i_c):
    i, c = i_c
    d = work / f"c{i}"; d.mkdir(parents=True, exist_ok=True)
    for p in list(spec_dir.glob("*.tla")) + list(spec_dir.glob("lib/*.tla")): shutil.copy(p, d / p.name)
    (d / "Search.tla").write_text(f"---- MODULE Search ----\nEXTENDS {module}\nCand == {c}\n====\n")
    (d / "Search.cfg").write_text(cfg_consts + "SPECIFICATION Spec\nINVARIANT Cand\nCHECK_DEADLOCK FALSE\n")
    r = subprocess.run([str(here.parent / "capped.sh"), str(tla_rs), "Search.tla", "--config", "Search.cfg", "--workers", "1"],
                       cwd=d, capture_output=True, text=True)
    out = r.stdout + r.stderr
    verdict = "HOLDS" if r.returncode == 0 else ("CAPPED" if "capped.sh" in out else ("ERROR" if "rror" in out and "violated" not in out.lower() else "fails"))
    return i, c, verdict
res = []
with cf.ThreadPoolExecutor(6) as ex:
    for i, c, v in ex.map(check, list(enumerate(cands))):
        print(f"{v:6} {c}", flush=True); res.append((c, v))
survivors = [c for c, v in res if v == "HOLDS"]
odd = [(c, v) for c, v in res if v not in ("HOLDS", "fails")]
print(f"\n{len(survivors)} of {len(cands)} hold on the model; {len(odd)} errors or capped")
for c in survivors: print("  ", c)
(work.parent / "survivors.txt").write_text("\n".join(survivors) + "\n")
