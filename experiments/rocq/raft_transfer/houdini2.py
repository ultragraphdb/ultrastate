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


import time, concurrent.futures as cf
# One lemma per event kind, stated for the concrete event; the premise is
# the event's own LocalEventOK or, for a message, its delivery.
KINDS = {
  "Raft":     ("t l",   "LocalEventOK (Raft t l)",   "Take p (Raft t l) st st'"),
  "Transfer": ("srv",   "LocalEventOK (Transfer srv)", "Take p (Transfer srv) st st'"),
  "Holds":    ("srv",   "LocalEventOK (Holds srv)",  "Take p (Holds srv) st st'"),
  "Abort":    ("",      "LocalEventOK Abort",        "Take p Abort st st'"),
  "Restart":  ("",      "LocalEventOK Restart",      "Take p Restart st st'"),
  "Deliver":  ("m",     "net st m /\\ to_of m = p",  "Take p (of_message m) st st'"),
}
HDR = "Hypothesis HN : 0 < N.\nHypothesis HM : 0 <= MaxTerm.\nHypothesis NoBug : Buggy = false.\n"

def defs(keep):
    d = "".join(f"Definition C_{k} (st : State) : Prop := {cands[k]}.\n" for k in keep)
    inv = " /\\ ".join(f"C_{k} st" for k in keep)
    return d + f"Definition Inv (st : State) : Prop := {inv}.\n"

def unf(keep):
    return ", ".join(f"C_{k}" for k in keep) + ", TypeOK, EndsWithItsTerm, StandsWhenReady"

def kind_lemma(keep, target, kind):
    args, pre, take = KINDS[kind]
    return (f"Lemma L_{target}_{kind} : forall st st' p {args}, Inv st -> Server p -> {pre} -> {take} -> C_{target} st'.\n"
            f"Proof. intros. unfold Inv, Take, {unf(keep)} in *. crush. Qed.\n")

def compile_(name, body, cap_s="300"):
    f = out / f"{name}.v"; f.write_text(base + HDR + tac + body + "End Spec.\n")
    t = time.time()
    r = subprocess.run([str(X / "capped.sh"), "rocq", "compile", str(f)], cwd=out, capture_output=True, text=True,
                       env={"CAP_S": cap_s, "CAP_MB": "4096", "PATH": "/opt/homebrew/bin:/usr/bin:/bin", "HOME": str(out)})
    ok = r.returncode == 0
    if not ok: (out / f"{name}.err").write_text(r.stdout + r.stderr)
    return ok, round(time.time() - t, 1)

def run_all(jobs):
    with cf.ThreadPoolExecutor(max_workers=6) as ex:
        fut = {ex.submit(compile_, n, b): n for n, b in jobs}
        return {fut[f]: f.result() for f in cf.as_completed(fut)}

keep = list(cands)
res = run_all([(f"I_{k}", defs(keep) + f"Lemma I_{k} : forall st, Init st -> C_{k} st.\nProof. intros st H. unfold Init, {unf(keep)} in *. crush. Qed.\n") for k in keep])
print("init:", {k: res[f"I_{k}"] for k in keep}, flush=True)
keep = [k for k in keep if res[f"I_{k}"][0]]
rnd = 0
while True:
    rnd += 1
    res = run_all([(f"S{rnd}_{k}_{kind}", defs(keep) + kind_lemma(keep, k, kind)) for k in keep for kind in KINDS])
    bad = sorted({k for k in keep for kind in KINDS if not res[f"S{rnd}_{k}_{kind}"][0]})
    for k in keep:
        print(f"round {rnd} {k}: " + " ".join(f"{kind}={'ok' if res[f'S{rnd}_{k}_{kind}'][0] else 'FAIL'}({res[f'S{rnd}_{k}_{kind}'][1]}s)" for kind in KINDS), flush=True)
    if not bad: break
    keep = [k for k in keep if k not in bad]
    print(f"round {rnd}: dropped {bad}", flush=True)
print("\nINDUCTIVE SET:"); [print(f"  {k}: {src[k]}") for k in keep]
print("targets kept:", all(k in keep for k in ("EndsWithItsTerm", "StandsWhenReady")))
(X / "kept.txt").write_text("\n".join(keep))
