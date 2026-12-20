# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0

"""Houdini over Rocq for raft_reads: the per-transition driver of the first
experiment, with this specification's event kinds and translation rules."""
import re, subprocess, sys, pathlib, time, concurrent.futures as cf
X = pathlib.Path(sys.argv[1]); out = X / "houdini"; out.mkdir(exist_ok=True)
base = (X / "RaftReads.v").read_text().rsplit("End Spec.", 1)[0]
tac = (X / "Tac.v.in").read_text()

FIELD = {"to": "to_of x", "from": "from_of x", "term": "mterm_of x", "read": "read_of x"}
POS = {"to": "a", "from": "b", "term": "c", "read": "d"}           # Check/Answer to from term read
def item(a, msg=None):
    a = a.strip()
    m = re.fullmatch(r"x\.(\w+)", a)
    if m: return POS[m.group(1)] if msg else FIELD[m.group(1)]
    m = re.fullmatch(r"nodes\[p\]\.(\w+)", a)
    if m: return f"{m.group(1)} (nodes st p)"
    return a
def tup(t, msg=None): return "(" + ", ".join(item(a, msg) for a in t.split(",")) + ")"

def rocq(c):
    m = re.fullmatch(r'\\A x \\in (\w+) : x\.tag = "(\w+)" => <<(.*)>> \\in (\w+)', c)
    if m:                                    # a tag guard -> one constructor
        s, tg, t, h = m.groups()
        return f"forall a b c d, {s} st ({tg} a b c d) -> {h} st {tup(t, 1)}"
    m = re.fullmatch(r"\\A x \\in (\w+) : (?:\\E (.*?) : )?<<(.*)>> \\in (\w+)", c)
    if m:
        s, qs, t, h = m.groups(); body = f"{h} st {tup(t)}"
        if qs:
            for v, ty in reversed([q.split("\\in") for q in qs.split(",")]):
                body = f"exists {v.strip()}, {ty.strip()} {v.strip()} /\\ {body}"
        return f"forall x, {s} st x -> {body}"
    m = re.fullmatch(r"\\A p \\in Server : nodes\[p\]\.(\w+) # (\w+) => <<(.*)>> \\in (\w+)", c)
    if m:
        f, v, t, h = m.groups()
        return f"forall p, Server p -> {f} (nodes st p) <> {v} -> {h} st {tup(t)}"
    m = re.fullmatch(r"\\A p \\in Server : \\A q \\in nodes\[p\]\.(\w+) : (q = p \\/ )?<<(.*)>> \\in (\w+)", c)
    if m:
        f, orp, t, h = m.groups()
        return f"forall p, Server p -> forall q, {f} (nodes st p) q = true -> {'q = p \\/ ' if orp else ''}{h} st {tup(t)}"
    m = re.fullmatch(r"\\A p \\in Server : nodes\[p\]\.(\w+) = p", c)
    if m: return f"forall p, Server p -> {m.group(1)} (nodes st p) = p"
    raise SystemExit(f"no rule for {c}")

cands = {"TypeOK": "TypeOK st", "EndsWithItsTerm": "EndsWithItsTerm st",
         "MajorityWasStillThere": "MajorityWasStillThere st"}
surv = [c for c in (X / "search" / "survivors.txt").read_text().split("\n") if c.strip()]
# Optimization 1, canonical form: a surviving "F[p].f = p" lets every other
# candidate write p for F[p].f; candidates equal after that are one.
eqs = [m.groups() for c in surv for m in [re.fullmatch(r"\\A p \\in \w+ : (\w+)\[p\]\.(\w+) = p", c)] if m]
canon, seen = [], set()
for c in surv:
    k = c
    for fn, f in eqs:
        if not re.fullmatch(r"\\A p \\in \w+ : \w+\[p\]\.\w+ = p", c): k = k.replace(f"{fn}[p].{f}", "p")
    if k not in seen: seen.add(k); canon.append(k)
# Optimization 2, existentials last: the closer cannot choose a witness, and
# every instance of an existential costs a case split.
deferred = [c for c in canon if "\\E" in c]
canon = [c for c in canon if "\\E" not in c]
print(f"{len(surv)} survivors -> {len(canon)} after canonical form, {len(deferred)} existentials deferred", flush=True)
for i, c in enumerate(canon): cands[f"S{i}"] = rocq(c)
src = dict(cands)
only = sys.argv[2:]                          # optional: restrict to these keys (debugging)
print("candidates:", list(cands), flush=True)

KINDS = {
  "Raft":    ("t r", "LocalEventOK (Raft t r)", "Take p (Raft t r) st st'"),
  "Ask":     ("",    "LocalEventOK Ask",        "Take p Ask st st'"),
  "Restart": ("",    "LocalEventOK Restart",    "Take p Restart st st'"),
  "Deliver": ("m",   "net st m /\\ to_of m = p", "Take p (of_message m) st st'"),
}
HDR = ("Hypothesis HN : 0 < N.\nHypothesis HM : 0 <= MaxTerm.\nHypothesis HI : 0 <= MaxIndex.\n"
       "Hypothesis HR : 0 <= MaxRead.\nHypothesis NoBug : Buggy = false.\n")
GIVEN = "TypeOK, EndsWithItsTerm, MajorityWasStillThere"
GIVEN_KEYS = ["TypeOK", "EndsWithItsTerm", "MajorityWasStillThere"]
def defs(keep):
    d = "".join(f"Definition C_{k} (st : State) : Prop := {cands[k]}.\n" for k in keep)
    return d + "Definition Inv (st : State) : Prop := " + " /\\ ".join(f"C_{k} st" for k in keep) + ".\n"
def unf(keep): return ", ".join(f"C_{k}" for k in keep) + ", " + GIVEN
def kind_lemma(keep, target, kind):
    args, pre, take = KINDS[kind]
    return (f"Lemma L_{target}_{kind} : forall st st' p {args}, Inv st -> Server p -> {pre} -> {take} -> C_{target} st'.\n"
            f"Proof. intros. unfold Inv, Take, {unf(keep)} in *. crush. Qed.\n")
def compile_(name, body):
    f = out / f"{name}.v"; f.write_text(base + HDR + tac + body + "End Spec.\n")
    t = time.time()
    r = subprocess.run([str(X / "capped.sh"), "rocq", "compile", str(f)], cwd=out, capture_output=True, text=True,
                       env={"CAP_S": "300", "CAP_MB": "4096", "PATH": "/opt/homebrew/bin:/usr/bin:/bin", "HOME": str(out)})
    if r.returncode != 0: (out / f"{name}.err").write_text(r.stdout + r.stderr)
    v = "ok" if r.returncode == 0 else ("CAP" if "capped.sh" in r.stdout + r.stderr else "FAIL")
    return v, round(time.time() - t, 1)
def run_all(jobs):
    with cf.ThreadPoolExecutor(max_workers=6) as ex:
        fut = {ex.submit(compile_, n, b): n for n, b in jobs}
        return {fut[f]: f.result() for f in cf.as_completed(fut)}

keep = list(cands)
targets = [k for k in keep if not only or k in only]
res = run_all([(f"I_{k}", defs(keep) + f"Lemma I_{k} : forall st, Init st -> C_{k} st.\nProof. intros st H. unfold Init, {unf(keep)} in *. crush. Qed.\n") for k in targets])
print("init:", {k: res[f"I_{k}"] for k in targets}, flush=True)
if only: keep_init = keep
else: keep = [k for k in keep if res[f"I_{k}"][0] == "ok"]
rnd = 0
while True:
    rnd += 1
    targets = [k for k in keep if not only or k in only]
    res = run_all([(f"S{rnd}_{k}_{kind}", defs(keep) + kind_lemma(keep, k, kind)) for k in targets for kind in KINDS])
    for k in targets:
        print(f"round {rnd} {k}: " + " ".join(f"{kind}={res[f'S{rnd}_{k}_{kind}'][0]}({res[f'S{rnd}_{k}_{kind}'][1]}s)" for kind in KINDS), flush=True)
    # The specification's own claims are never dropped: a failure there is a
    # gap in the tactic, reported as an open obligation.
    failed = sorted({k for k in targets for kind in KINDS if res[f"S{rnd}_{k}_{kind}"][0] == "FAIL"})
    open_obl = [f"{k}/{kind}" for k in targets if k in GIVEN_KEYS for kind in KINDS if res[f"S{rnd}_{k}_{kind}"][0] != "ok"]
    bad = [k for k in failed if k not in GIVEN_KEYS]
    unknown = sorted({k for k in targets for kind in KINDS if res[f"S{rnd}_{k}_{kind}"][0] == "CAP"})
    if unknown: print(f"round {rnd}: unknown (capped) {unknown}", flush=True)
    if only or not bad:
        if unknown: print("STOPPED: capped lemmas leave the set unproved", flush=True)
        break
    keep = [k for k in keep if k not in bad]
    print(f"round {rnd}: dropped {bad}", flush=True)
print("\nINDUCTIVE SET:"); [print(f"  {k}: {src[k]}") for k in keep]
print("open obligations (tactic gaps or capped):", open_obl or "none")
print("PROVED:", not open_obl)
if not only: (X / "kept.txt").write_text("\n".join(keep))
