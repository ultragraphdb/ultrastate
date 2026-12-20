# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0

"""The hybrid: the TLAPS invariant of raft_sessions, written in Rocq by the
translation rules, with each conjunct proved preserved per event kind by the
generic tactic. Nothing is dropped; a failing lemma is an open obligation."""
import subprocess, sys, pathlib, time, concurrent.futures as cf
X = pathlib.Path(sys.argv[1]); out = X / "hybrid"; out.mkdir(exist_ok=True)
base = (X / "RaftSessions.v").read_text().rsplit("End Spec.", 1)[0]
tac = (X / "Tac.v.in").read_text()
only = sys.argv[2:]

# New(a, i) and Gives(a, d, k, t) of RaftSessionsProof.tla, in the trigger form
# of rule R20: an index quantifier ranges over the entries the log has.
DEFS = r'''
Definition New (a : list (Z * Z)) (i : Z) : Prop :=
  forall j cj sj, entry a j = Some (cj, sj) -> forall ci si, entry a i = Some (ci, si) -> j < i -> cj = ci -> sj < si.
'''
C = {
 "TypeOK": "TypeOK st",
 "MeP":  "forall p, Server p -> me (nodes st p) = p",
 # Gives(log, ran, nodes[p].at, nodes[p].last)
 "N1":  "agreed st -> forall p, Server p -> pos (nodes st p) <= len (log st)",
 "N2a": "agreed st -> forall p, Server p -> forall i c s, entry (log st) i = Some (c, s) -> i <= pos (nodes st p) -> s <= last (nodes st p) c",
 "N2b": "agreed st -> forall p, Server p -> forall i c s, entry (log st) i = Some (c, s) -> i <= pos (nodes st p) -> New (log st) i -> ran st i",
 "N3":  "agreed st -> forall p, Server p -> forall c, Client c -> last (nodes st p) c = 0 \\/ exists i, entry (log st) i = Some (c, last (nodes st p) c) /\\ i <= pos (nodes st p) /\\ New (log st) i",
 # Gives(log, ran, m.at, m.last)
 "M1":  "agreed st -> forall t a l, net st (Snapshot t a l) -> a <= len (log st)",
 "M2a": "agreed st -> forall t a l, net st (Snapshot t a l) -> forall i c s, entry (log st) i = Some (c, s) -> i <= a -> s <= l c",
 "M2b": "agreed st -> forall t a l, net st (Snapshot t a l) -> forall i c s, entry (log st) i = Some (c, s) -> i <= a -> New (log st) i -> ran st i",
 "M3":  "agreed st -> forall t a l, net st (Snapshot t a l) -> forall c, Client c -> l c = 0 \\/ exists i, entry (log st) i = Some (c, l c) /\\ i <= a /\\ New (log st) i",
 # \A i \in ran : i <= Len(log) /\ New(log, i)
 "R1":  "agreed st -> forall i, ran st i -> i <= len (log st)",
 "R2":  "agreed st -> forall i, ran st i -> New (log st) i",
 # \A i \in skipped : i <= Len(log) /\ ~ New(log, i) /\ \E j \in ran : ...
 "S1":  "agreed st -> forall i, skipped st i -> i <= len (log st)",
 "S2":  "agreed st -> forall i, skipped st i -> ~ New (log st) i",
 "S3":  "agreed st -> forall i c s, skipped st i -> entry (log st) i = Some (c, s) -> exists j c' s', entry (log st) j = Some (c', s') /\\ ran st j /\\ j < i /\\ c' = c /\\ s <= s'",
}
KINDS = {
  "Apply":   ("c sr", "LocalEventOK (Apply c sr)", "Take p (Apply c sr) st st'"),
  "Ship":    ("t",    "LocalEventOK (Ship t)",     "Take p (Ship t) st st'"),
  "Restart": ("",     "LocalEventOK Restart",      "Take p Restart st st'"),
  "Deliver": ("m",    "net st m /\\ to_of m = p",  "Take p (of_message m) st st'"),
}
HDR = ("Hypothesis HN : 0 < N.\nHypothesis HC : 0 <= MaxClient.\nHypothesis HS : 0 <= MaxSerial.\n"
       "Hypothesis HI : 0 <= MaxIndex.\nHypothesis NoBug : Buggy = false.\n")
keys = list(C)
defs = DEFS + "".join(f"Definition C_{k} (st : State) : Prop := {C[k]}.\n" for k in keys) \
     + "Definition Inv (st : State) : Prop := " + " /\\ ".join(f"C_{k} st" for k in keys) + ".\n"
unf = ", ".join(f"C_{k}" for k in keys) + ", TypeOK, New"
def compile_(name, body):
    f = out / f"{name}.v"; f.write_text(base + HDR + tac + defs + body + "End Spec.\n")
    t = time.time()
    r = subprocess.run([str(X / "capped.sh"), "rocq", "compile", str(f)], cwd=out, capture_output=True, text=True,
                       env={"CAP_S": "300", "CAP_MB": "4096", "PATH": "/opt/homebrew/bin:/usr/bin:/bin", "HOME": str(out)})
    if r.returncode != 0: (out / f"{name}.err").write_text(r.stdout + r.stderr)
    v = "ok" if r.returncode == 0 else ("CAP" if "capped.sh" in r.stdout + r.stderr else "FAIL")
    return v, round(time.time() - t, 1)
jobs = []
for k in keys:
    if only and k not in only: continue
    jobs.append((f"I_{k}", f"Lemma I_{k} : forall st, Init st -> C_{k} st.\nProof. intros st H. unfold Init, {unf} in *. crush. Qed.\n"))
    for kind, (args, pre, take) in KINDS.items():
        jobs.append((f"L_{k}_{kind}", f"Lemma L_{k}_{kind} : forall st st' p {args}, Inv st -> Server p -> {pre} -> {take} -> C_{k} st'.\n"
                                      f"Proof. intros. unfold Inv, Take, {unf} in *. crush. Qed.\n"))
with cf.ThreadPoolExecutor(max_workers=6) as ex:
    fut = {ex.submit(compile_, n, b): n for n, b in jobs}
    res = {fut[f]: f.result() for f in cf.as_completed(fut)}
for k in keys:
    if only and k not in only: continue
    print(f"{k:8} init={res[f'I_{k}'][0]}({res[f'I_{k}'][1]}s) " + " ".join(f"{kind}={res[f'L_{k}_{kind}'][0]}({res[f'L_{k}_{kind}'][1]}s)" for kind in KINDS), flush=True)
bad = [n for n, (v, _) in res.items() if v != "ok"]
print(f"\n{len(res) - len(bad)} of {len(res)} lemmas proved; open: {sorted(bad) or 'none'}")
