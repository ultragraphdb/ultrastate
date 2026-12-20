# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0

"""The hybrid for paxos_single: SynodInvariant.tla's invariant, written in
Rocq by the translation rules, each conjunct proved preserved per event kind
by the generic tactic. Nothing is dropped; a failing lemma is an open
obligation. Usage: hybrid.py DIR [conjunct ...]"""
import subprocess, sys, pathlib, time, concurrent.futures as cf
X = pathlib.Path(sys.argv[1]); out = X / "hybrid"; out.mkdir(exist_ok=True)
base = (X / "Synod.v").read_text().rsplit("End Spec.", 1)[0]
tac = (X / "Tac.v.in").read_text()
only = sys.argv[2:]
DEFS = r'''
Definition OptB (x : Z) : Prop := -1 <= x <= MaxBallot.
Definition OptD (x : Z) : Prop := -1 <= x <= MaxDecree.
Definition SlotOK (v : Slot) : Prop :=
  OptB (bal v) /\ OptD (dec v) /\ (got v = false -> bal v = -1 /\ dec v = -1).
Definition NodeOK (s : Node) : Prop :=
  Priest (me s) /\ OptD (outcome s) /\ OptB (lastTried s) /\ OptB (prevBal s) /\ OptD (prevDec s) /\
  OptB (nextBal s) /\ (forall q, Priest q -> SlotOK (prevVotes s q)) /\
  (forall q, quorum s q = true -> Priest q) /\ (forall q, voters s q = true -> Priest q) /\ OptD (decree s).
Definition MessageOK (m : Message) : Prop :=
  match m with
  | NextBallot t b => Priest t /\ Ballot b
  | LastVote t b p vb vd => Priest t /\ Ballot b /\ Priest p /\ OptB vb /\ OptD vd
  | BeginBallot t b d => Priest t /\ Ballot b /\ Decree d
  | Voted t b p => Priest t /\ Ballot b /\ Priest p
  | Success t d => Priest t /\ Decree d end.
Definition TypeOK (st : State) : Prop :=
  (forall p, Priest p -> NodeOK (nodes st p)) /\ (forall m, net st m -> MessageOK m) /\
  (forall a b d, votes st a (b, d) -> Priest a /\ Ballot b /\ Decree d).
Definition Promise (st : State) (q b vb vd : Z) : Prop :=
  b <= nextBal (nodes st q) /\ vb < b /\ (vb <> -1 -> votes st q (vb, vd)) /\
  (forall b' d', votes st q (b', d') -> b' < b -> b' <= vb).
Definition Shows (st : State) (Q : Z -> bool) (b v : Z) : Prop :=
  (forall a, Q a = true -> b <= nextBal (nodes st a)) /\
  exists c, -1 <= c <= b - 1 /\ (c <> -1 -> exists a, Q a = true /\ votes st a (c, v)) /\
            (forall a, Q a = true -> forall d w, votes st a (d, w) -> ~ (c + 1 <= d <= b - 1)).
Definition Safe (st : State) (b d : Z) : Prop :=
  exists Q, majb Q = true /\ (forall a, Q a = true -> Priest a) /\ Shows st Q b d.
Definition Chosen (st : State) (v : Z) : Prop := exists b, Ballot b /\ MajP (fun a => votes st a (b, v)).
(* The library for modulus and CHOOSE: what lia cannot see into. *)
Lemma owner_ok : forall b, 0 <= Owner b <= N - 1.
Proof. intros b. unfold Owner. pose proof (Z.mod_pos_bound b N HN). lia. Qed.
Lemma choose_in : forall l P, In (choose l P) l \/ choose l P = 0.
Proof. intros l P. unfold choose. destruct (find P l) eqn:E; [left; apply find_some in E; tauto | right; reflexivity]. Qed.
Lemma maxvotedec_ok : forall s, NodeOK s -> -1 <= MaxVoteDec s <= MaxDecree.
Proof.
  intros s Hs. unfold NodeOK, SlotOK, OptB, OptD in Hs. destruct Hs as [_ [_ [_ [_ [_ [_ [Hv _]]]]]]].
  unfold MaxVoteDec. cbv zeta. destruct (MaxVoteBal s =? NoBallot); [unfold NoDecree; lia|].
  match goal with |- context [choose priests ?P] => destruct (choose_in priests P) as [Hi|Hi] end.
  - apply priests_in in Hi. destruct (Hv _ Hi) as [_ [Hd _]]. exact Hd.
  - rewrite Hi. assert (H0 : Priest 0) by (unfold Priest; lia). destruct (Hv _ H0) as [_ [Hd _]]. exact Hd.
Qed.
'''
C = {
 "TypeOK": "TypeOK st",
 # LedgerInv
 "L1": "forall p, Priest p -> me (nodes st p) = p",
 "L2": "forall p, Priest p -> prevBal (nodes st p) <> -1 -> votes st p (prevBal (nodes st p), prevDec (nodes st p))",
 "L3": "forall p, Priest p -> forall b d, votes st p (b, d) -> b <= prevBal (nodes st p)",
 "L4": "forall p, Priest p -> lastTried (nodes st p) <> -1 -> Owner (lastTried (nodes st p)) = p",
 # SlipInv
 "S1": "forall p, Priest p -> status (nodes st p) <> Idle -> lastTried (nodes st p) <> -1",
 "S2": "forall p, Priest p -> status (nodes st p) <> Idle -> forall q, Priest q -> got (prevVotes (nodes st p) q) = true -> Promise st q (lastTried (nodes st p)) (bal (prevVotes (nodes st p) q)) (dec (prevVotes (nodes st p) q))",
 "S3": "forall p, Priest p -> status (nodes st p) = Polling -> decree (nodes st p) <> -1",
 "S4": "forall p, Priest p -> status (nodes st p) = Polling -> majb (quorum (nodes st p)) = true",
 "S5": "forall p, Priest p -> status (nodes st p) = Polling -> Safe st (lastTried (nodes st p)) (decree (nodes st p))",
 "S6": "forall p, Priest p -> status (nodes st p) = Polling -> forall q, voters (nodes st p) q = true -> votes st q (lastTried (nodes st p), decree (nodes st p))",
 # PromiseInv
 "P1": "forall t b q vb vd, net st (LastVote t b q vb vd) -> Promise st q b vb vd",
 # BeginInv
 "B1": "forall t b d, net st (BeginBallot t b d) -> Safe st b d",
 "B2": "forall t b d, net st (BeginBallot t b d) -> b <= lastTried (nodes st (Owner b))",
 "B3": "forall t b d, net st (BeginBallot t b d) -> lastTried (nodes st (Owner b)) = b -> status (nodes st (Owner b)) <> Trying",
 "B4": "forall t b d, net st (BeginBallot t b d) -> lastTried (nodes st (Owner b)) = b -> status (nodes st (Owner b)) = Polling -> decree (nodes st (Owner b)) = d",
 "B5": "forall t b d, net st (BeginBallot t b d) -> forall t' d', net st (BeginBallot t' b d') -> d' = d",
 # VotedInv
 "V1": "forall t b q, net st (Voted t b q) -> exists d, Decree d /\\ votes st q (b, d)",
 "V2": "forall q b d, votes st q (b, d) -> exists t, net st (BeginBallot t b d)",
 # OutcomeInv
 "O1": "forall p, Priest p -> outcome (nodes st p) <> -1 -> Chosen st (outcome (nodes st p))",
 "O2": "forall t d, net st (Success t d) -> Chosen st d",
}
KINDS = {
  "TryNewBallot":    ("b", "Ballot b", "TryNewBallot b"),
  "SendNextBallot":  ("t", "Priest t", "SendNextBallot t"),
  "SendBeginBallot": ("t", "Priest t", "SendBeginBallot t"),
  "SendSuccess":     ("t", "Priest t", "SendSuccess t"),
  "StartPolling":    ("q d", "(forall x, q x = true -> Priest x) /\\ Decree d", "StartPolling q d"),
  "SendLastVote":    ("", "True", "SendLastVote"),
  "SendVoted":       ("", "True", "SendVoted"),
  "Succeed":         ("", "True", "Succeed"),
  "Forget":          ("", "True", "Forget"),
  "NextBallot":      ("b", "net st (NextBallot p b)", "ENextBallot p b"),
  "LastVote":        ("b q vb vd", "net st (LastVote p b q vb vd)", "ELastVote p b q vb vd"),
  "BeginBallot":     ("b d", "net st (BeginBallot p b d)", "EBeginBallot p b d"),
  "Voted":           ("b q", "net st (Voted p b q)", "EVoted p b q"),
  "Success":         ("d", "net st (Success p d)", "ESuccess p d"),
}
HDR = ("Hypothesis HN : 0 < N.\nHypothesis HB : 0 <= MaxBallot.\nHypothesis HD : 0 <= MaxDecree.\n"
       "Hypothesis NoBug : Buggy = false.\n")
keys = list(C)
defs = DEFS + "".join(f"Definition C_{k} (st : State) : Prop := {C[k]}.\n" for k in keys) \
     + "Definition Inv (st : State) : Prop := " + " /\\ ".join(f"C_{k} st" for k in keys) + ".\n"
unf = ", ".join(f"C_{k}" for k in keys) + ", TypeOK, Promise, Safe, Shows, Chosen, OptB, OptD"
def compile_(name, body):
    f = out / f"{name}.v"; f.write_text(base + HDR + defs + tac + body + "End Spec.\n")
    t = time.time()
    r = subprocess.run([str(X / "capped.sh"), "rocq", "compile", str(f)], cwd=out, capture_output=True, text=True,
                       env={"CAP_S": "300", "CAP_MB": "4096", "PATH": "/opt/homebrew/bin:/usr/bin:/bin", "HOME": str(out)})
    if r.returncode != 0: (out / f"{name}.err").write_text(r.stdout + r.stderr)
    v = "ok" if r.returncode == 0 else ("CAP" if "capped.sh" in r.stdout + r.stderr else "FAIL")
    return v, round(time.time() - t, 1)
def lemma(name, k, kind, hyp):
    args, pre, ev = KINDS[kind]
    return (name, f"Lemma {name} : forall st st' p {args}, {hyp} -> Priest p -> {pre} -> TakeEq p ({ev}) st st' -> C_{k} st'.\n"
                  f"Proof. intros. unfold Inv, TakeEq, {unf} in *. crush. Qed.\n")
def run(jobs):
    with cf.ThreadPoolExecutor(max_workers=6) as ex:
        fut = {ex.submit(compile_, n, b): n for n, b in jobs}
        return {fut[f]: f.result() for f in cf.as_completed(fut)}
sel = [k for k in keys if not only or k in only]
jobs = [(f"I_{k}", f"Lemma I_{k} : forall st, Init st -> C_{k} st.\nProof. intros st H. unfold Init, {unf} in *. crush. Qed.\n") for k in sel]
own = lambda k: "TypeOK st" if k == "TypeOK" else f"TypeOK st -> C_{k} st"
jobs += [lemma(f"L_{k}_{kind}", k, kind, own(k)) for k in sel for kind in KINDS]
res = run(jobs)
stage1 = {n for n, (v, _) in res.items() if v == "ok"}
again = [(k, kind) for k in sel for kind in KINDS if f"L_{k}_{kind}" not in stage1]
print(f"stage 1 (own conjunct and TypeOK): {len(stage1)} of {len(res)} proved; {len(again)} go to stage 2", flush=True)
res.update(run([lemma(f"L_{k}_{kind}", k, kind, "Inv st") for k, kind in again]))
for k in keys:
    if only and k not in only: continue
    print(f"{k:7} init={res[f'I_{k}'][0]} " + " ".join(f"{kind[:9]}={res[f'L_{k}_{kind}'][0]}({res[f'L_{k}_{kind}'][1]}s)" for kind in KINDS), flush=True)
bad = [n for n, (v, _) in res.items() if v != "ok"]
print(f"\n{len(res) - len(bad)} of {len(res)} lemmas proved; open: {sorted(bad) or 'none'}")
