# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0

"""Houdini over Rocq: keep the largest subset of candidate invariants whose
every member the generic tactic proves preserved, assuming the whole subset."""
import re, subprocess, sys, pathlib
X = pathlib.Path(sys.argv[1]); out = X / "houdini"; out.mkdir(exist_ok=True)
base = (X / "RaftTransfer.v").read_text().rsplit("End Spec.", 1)[0]
tac = (X / "Tac.v.in").read_text()

def item(a, kind):
    a = a.strip()
    m = re.fullmatch(r"x\.(\w+)", a)
    if m: return {"term": "mterm_of x", "to": "to_of x"}[m.group(1)]
    m = re.fullmatch(r"nodes\[p\]\.(\w+)", a)
    if m: return f"{m.group(1)} (nodes st p)"
    return a

def rocq(c):
    m = re.fullmatch(r"\\A x \\in (\w+) : (?:\\E (.*?) : )?<<(.*)>> \\in (\w+)", c)
    if m:
        s, qs, tup, h = m.groups()
        body = f"{h} st ({', '.join(item(a, 1) for a in tup.split(','))})"
        if qs:
            vs = [q.split("\\in") for q in qs.split(",")]
            for v, t in reversed(vs): body = f"exists {v.strip()}, {t.strip()} {v.strip()} /\\ {body}"
        return f"forall x, {s} st x -> {body}"
    m = re.fullmatch(r"\\A p \\in Server : nodes\[p\]\.(\w+) => <<(.*)>> \\in (\w+)", c)
    if m:
        b, tup, h = m.groups()
        return f"forall p, Server p -> {b} (nodes st p) = true -> {h} st ({', '.join(item(a, 2) for a in tup.split(','))})"
    m = re.fullmatch(r"\\A p \\in Server : nodes\[p\]\.(\w+) = p", c)
    if m: return f"forall p, Server p -> {m.group(1)} (nodes st p) = p"
    raise SystemExit(f"no rule for {c}")

given = {"TypeOK": "TypeOK st", "EndsWithItsTerm": "EndsWithItsTerm st", "StandsWhenReady": "StandsWhenReady st"}
cands = dict(given)
for i, c in enumerate((X / "search" / "survivors.txt").read_text().split("\n")):
    if c.strip(): cands[f"S{i}"] = rocq(c)
# A candidate with an existential in place of a term is implied by the
# candidate with the term, when that one survived too: drop it.
surv = [c for c in (X / "search" / "survivors.txt").read_text().split("\n") if c.strip()]
for i, c in enumerate(surv):
    if "\\E" in c and any("\\E" not in d and d.split(":")[0] == c.split(":")[0] and d.split("\\in ")[-1] == c.split("\\in ")[-1] for d in surv):
        cands.pop(f"S{i}", None)
print("candidates:", list(cands))
src = {k: v for k, v in cands.items()}

def file_for(keep, target, which):
    defs = "".join(f"Definition C_{k} (st : State) : Prop := {cands[k]}.\n" for k in keep)
    inv = " /\\ ".join(f"C_{k} st" for k in keep)
    unf = ", ".join(f"C_{k}" for k in keep) + ", TypeOK, EndsWithItsTerm, StandsWhenReady"
    if which == "init":
        lemma = f"Lemma it : forall st, Init st -> C_{target} st.\nProof. intros st H. unfold Init, {unf} in *. crush. Qed.\n"
    else:
        lemma = (f"Definition Inv (st : State) : Prop := {inv}.\n"
                 f"Lemma st : forall st st', Inv st -> Next st st' -> C_{target} st'.\n"
                 f"Proof. intros st st' HI HX. unfold Inv, Next, Take, {unf} in *. crush. Qed.\n")
    return (base + "Hypothesis HN : 0 < N.\nHypothesis HM : 0 <= MaxTerm.\nHypothesis NoBug : Buggy = false.\n"
            + tac + defs + lemma + "End Spec.\n")

def proves(keep, target, which):
    f = out / f"H_{target}_{which}.v"; f.write_text(file_for(keep, target, which))
    r = subprocess.run([str(X / "capped.sh"), "rocq", "compile", str(f)], cwd=out,
                       capture_output=True, text=True, env={"CAP_S": "300", "CAP_MB": "4096", "PATH": "/opt/homebrew/bin:/usr/bin:/bin"})
    if r.returncode != 0: (out / f"H_{target}_{which}.err").write_text(r.stdout + r.stderr)
    return r.returncode == 0

import os
if os.environ.get("ONE"):
    k = os.environ["ONE"]; print(k, "step proved:", proves(list(cands), k, "step")); raise SystemExit
keep = list(cands)
init_ok = {k for k in keep if proves(keep, k, "init")}
print("init holds for:", sorted(init_ok)); keep = [k for k in keep if k in init_ok]
rnd = 0
while True:
    rnd += 1
    bad = [k for k in keep if not proves(keep, k, "step")]
    print(f"round {rnd}: {len(keep)} kept, not proved preserved: {bad}")
    if not bad: break
    keep = [k for k in keep if k not in bad]
print("\nINDUCTIVE SET:"); [print(f"  {k}: {src[k]}") for k in keep]
print("targets proved:", all(k in keep for k in ("EndsWithItsTerm", "StandsWhenReady")))
