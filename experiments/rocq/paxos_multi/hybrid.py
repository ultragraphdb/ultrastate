# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0

"""The hybrid for paxos_multi: ParliamentInvariant.tla's invariant, written in
Rocq by the translation rules, each conjunct proved preserved per event kind
by the generic tactic. Nothing is dropped; a failing lemma is an open
obligation. Usage: hybrid.py DIR [conjunct ...]"""
import subprocess, sys, pathlib, time, concurrent.futures as cf
X = pathlib.Path(sys.argv[1]); out = X / "hybrid"; out.mkdir(exist_ok=True)
base = (X / "Parliament.v").read_text().rsplit("End Spec.", 1)[0]
tac = (X / "Tac.v.in").read_text()
only = sys.argv[2:]
DEFS = r'''
Definition OptB (x : Z) : Prop := -1 <= x <= MaxBallot.
Definition OptD (x : Z) : Prop := -1 <= x <= MaxDecree.
Definition OptN (x : Z) : Prop := -1 <= x <= MaxNumber.
Definition VoteOK (v : Vote) : Prop := OptB (bal v) /\ OptD (dec v).
Definition NodeOK (s : Node) : Prop :=
  Legislator (me s) /\ (forall k, Number k -> OptD (outcome s k)) /\ OptB (lastTried s) /\ OptB (nextBal s) /\
  (forall k, Number k -> OptB (prevBal s k)) /\ (forall k, Number k -> OptD (prevDec s k)) /\
  (forall q, senders s q = true -> Legislator q) /\ (forall k, Number k -> VoteOK (maxVote s k)) /\
  (forall q, quorum s q = true -> Legislator q) /\ (forall k, Number k -> OptD (decree s k)) /\
  (forall k, Number k -> forall q, voters s k q = true -> Legislator q).
Definition MessageOK (m : Message) : Prop :=
  match m with
  | NextBallot t b n => Legislator t /\ Ballot b /\ OptN n
  | LastVote t b p v kn => Legislator t /\ Ballot b /\ Legislator p /\ (forall k, Number k -> VoteOK (v k)) /\
                           (forall k, Number k -> OptD (kn k))
  | BeginBallot t b q k d => Legislator t /\ Ballot b /\ (forall x, q x = true -> Legislator x) /\ Number k /\ Decree d
  | Voted t b k p => Legislator t /\ Ballot b /\ Number k /\ Legislator p
  | Success t k d => Legislator t /\ Number k /\ Decree d end.
Definition TypeOK (st : State) : Prop :=
  (forall p, Legislator p -> NodeOK (nodes st p)) /\ (forall m, net st m -> MessageOK m) /\
  (forall a k b d, votes st a k (b, d) -> Legislator a /\ Number k /\ Ballot b /\ Decree d).
Definition IsImportant (d : Z) : Prop := d <> -1 /\ d <> OliveDay.
Definition Promise (st : State) (k q b vb vd : Z) : Prop :=
  b <= nextBal (nodes st q) /\ vb < b /\ (vb <> -1 -> votes st q k (vb, vd)) /\
  (forall b' d', votes st q k (b', d') -> b' < b -> b' <= vb).
Definition Covers (st : State) (k : Z) (Q : Z -> bool) (b : Z) (v : Vote) : Prop :=
  bal v < b /\ (bal v = -1 -> dec v = -1) /\ (bal v <> -1 -> exists q, Q q = true /\ votes st q k (bal v, dec v)) /\
  (forall q, Q q = true -> forall b' d', votes st q k (b', d') -> b' < b -> b' <= bal v).
Definition Shows (st : State) (k : Z) (Q : Z -> bool) (b d : Z) : Prop :=
  (forall a, Q a = true -> b <= nextBal (nodes st a)) /\
  exists c, -1 <= c <= b - 1 /\ (c <> -1 -> exists a, Q a = true /\ votes st a k (c, d)) /\
            (forall a, Q a = true -> forall x w, votes st a k (x, w) -> ~ (c + 1 <= x <= b - 1)).
Definition Safe (st : State) (k b d : Z) : Prop :=
  exists Q, majb Q = true /\ (forall a, Q a = true -> Legislator a) /\ Shows st k Q b d.
Definition Chosen (st : State) (k d : Z) : Prop := Decree d /\ exists b, Ballot b /\ MajP (fun a => votes st a k (b, d)).
(* The library for modulus and CHOOSE: what lia cannot see into. *)
Lemma owner_ok : forall b, 0 <= Owner b <= N - 1.
Proof. intros b. unfold Owner. pose proof (Z.mod_pos_bound b N HN). lia. Qed.
Lemma prefix_spec : forall s k, Number k -> k <= Prefix s -> outcome s k <> -1.
Proof.
  intros s k Hk Hle. unfold Prefix in Hle. destruct (forallb _ numbers) eqn:E.
  - rewrite forallb_forall in E. specialize (E k (proj2 (numbers_in k) Hk)). apply negb_true_iff, Z.eqb_neq in E. exact E.
  - unfold choose in Hle. destruct (find _ numbers) as [c|] eqn:F.
    + apply find_some in F. destruct F as [_ F]. apply andb_true_iff in F. destruct F as [_ F].
      rewrite forallb_forall in F. assert (Hz : In k (zr 0 (c - 1))) by (apply zr_in; unfold Number in Hk; lia).
      specialize (F k Hz). apply negb_true_iff, Z.eqb_neq in F. exact F.
    + unfold Number in Hk. lia.
Qed.
'''
L = "Legislator p"
C = {
 "TypeOK": "TypeOK st",
 # LedgerInv
 "L1": "forall p, Legislator p -> me (nodes st p) = p",
 "L2": "forall p, Legislator p -> lastTried (nodes st p) <> -1 -> Owner (lastTried (nodes st p)) = p",
 "L3": "forall p, Legislator p -> forall k, Number k -> prevBal (nodes st p) k <= nextBal (nodes st p)",
 "L4": "forall p, Legislator p -> forall k, Number k -> prevBal (nodes st p) k <> -1 -> votes st p k (prevBal (nodes st p) k, prevDec (nodes st p) k)",
 "L5": "forall p, Legislator p -> forall k, Number k -> forall b d, votes st p k (b, d) -> b <= prevBal (nodes st p) k",
 "L6": "forall p, Legislator p -> forall k, Number k -> prevBal (nodes st p) k = -1 -> prevDec (nodes st p) k = -1",
 # SlipInv: Held, Waits, Polls
 "H1": "forall p, Legislator p -> status (nodes st p) <> Idle -> lastTried (nodes st p) <> -1",
 "H2": "forall p, Legislator p -> status (nodes st p) <> Idle -> forall q, senders (nodes st p) q = true -> lastTried (nodes st p) <= nextBal (nodes st q)",
 "H3": "forall p, Legislator p -> status (nodes st p) <> Idle -> forall k, Number k -> outcome (nodes st p) k = -1 -> Covers st k (senders (nodes st p)) (lastTried (nodes st p)) (maxVote (nodes st p) k)",
 "W1": "forall p, Legislator p -> status (nodes st p) = Trying -> forall k, Number k -> decree (nodes st p) k = -1",
 "W2": "forall p, Legislator p -> status (nodes st p) = Trying -> forall k, Number k -> forall q, voters (nodes st p) k q = false",
 "P1": "forall p, Legislator p -> status (nodes st p) = Polling -> majb (quorum (nodes st p)) = true",
 "P2": "forall p, Legislator p -> status (nodes st p) = Polling -> forall q, quorum (nodes st p) q = senders (nodes st p) q",
 "P3": "forall p, Legislator p -> status (nodes st p) = Polling -> forall k, Number k -> decree (nodes st p) k <> -1 -> Safe st k (lastTried (nodes st p)) (decree (nodes st p) k)",
 "P4": "forall p, Legislator p -> status (nodes st p) = Polling -> forall k, Number k -> forall q, voters (nodes st p) k q = true -> votes st q k (lastTried (nodes st p), decree (nodes st p) k)",
 # FreshInv
 "F1": "forall p, Legislator p -> forall k, Number k -> status (nodes st p) = Polling -> IsImportant (decree (nodes st p) k) -> dec (maxVote (nodes st p) k) = -1 -> forall i, Number i -> k <= i -> forall q, quorum (nodes st p) q = true -> forall b d, votes st q i (b, d) -> lastTried (nodes st p) <= b",
 # PrefixInv
 "X1": "forall t b n, net st (NextBallot t b n) -> forall k, Number k -> k <= n -> outcome (nodes st (Owner b)) k <> -1",
 # ReportInv
 "R1": "forall t b q v kn, net st (LastVote t b q v kn) -> b <= nextBal (nodes st q)",
 "R2": "forall t b q v kn, net st (LastVote t b q v kn) -> forall k, Number k -> kn k <> -1 \\/ outcome (nodes st (Owner b)) k <> -1 \\/ (Promise st k q b (bal (v k)) (dec (v k)) /\\ (bal (v k) = -1 -> dec (v k) = -1))",
 # BeginInv
 "B1": "forall t b Q k d, net st (BeginBallot t b Q k d) -> Safe st k b d",
 "B2": "forall t b Q k d, net st (BeginBallot t b Q k d) -> b <= lastTried (nodes st (Owner b))",
 "B3": "forall t b Q k d, net st (BeginBallot t b Q k d) -> lastTried (nodes st (Owner b)) = b -> status (nodes st (Owner b)) <> Trying",
 "B4": "forall t b Q k d, net st (BeginBallot t b Q k d) -> lastTried (nodes st (Owner b)) = b -> status (nodes st (Owner b)) = Polling -> decree (nodes st (Owner b)) k = d",
 "B5": "forall t b Q k d, net st (BeginBallot t b Q k d) -> forall t' Q' d', net st (BeginBallot t' b Q' k d') -> d' = d",
 # VotedInv
 "V1": "forall t b k q, net st (Voted t b k q) -> exists d, Decree d /\\ votes st q k (b, d)",
 "V2": "forall q, Legislator q -> forall k, Number k -> forall b d, votes st q k (b, d) -> exists t Q, net st (BeginBallot t b Q k d)",
 # OutcomeInv
 "O1": "forall p, Legislator p -> forall k, Number k -> outcome (nodes st p) k <> -1 -> Chosen st k (outcome (nodes st p) k)",
 "O2": "forall t k d, net st (Success t k d) -> Chosen st k d",
 "O3": "forall t b q v kn, net st (LastVote t b q v kn) -> forall k, Number k -> kn k <> -1 -> Chosen st k (kn k)",
}
KINDS = {
  "TryNewBallot": ("b", "Ballot b", "TryNewBallot b"),
  "Propose":      ("num d", "Number num /\\ Decree d", "Propose num d"),
  "Forget":       ("", "True", "Forget"),
  "NextBallot":   ("b n", "net st (NextBallot p b n)", "ENextBallot p b n"),
  "LastVote":     ("b q v kn", "net st (LastVote p b q v kn)", "ELastVote p b q v kn"),
  "BeginBallot":  ("b Q k d", "net st (BeginBallot p b Q k d)", "EBeginBallot p b Q k d"),
  "Voted":        ("b k q", "net st (Voted p b k q)", "EVoted p b k q"),
  "Success":      ("k d", "net st (Success p k d)", "ESuccess p k d"),
}
HDR = ("Hypothesis HN : 0 < N.\nHypothesis HB : 0 <= MaxBallot.\nHypothesis HD : 0 <= MaxDecree.\n"
       "Hypothesis HM : 0 <= MaxNumber.\nHypothesis NoBug : Buggy = false.\n")
keys = list(C)
defs = DEFS + "".join(f"Definition C_{k} (st : State) : Prop := {C[k]}.\n" for k in keys) \
     + "Definition Inv (st : State) : Prop := " + " /\\ ".join(f"C_{k} st" for k in keys) + ".\n"
unf = ", ".join(f"C_{k}" for k in keys) + ", TypeOK, Promise, Covers, Safe, Shows, Chosen, IsImportant, OptB, OptD, OptN"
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
    return (name, f"Lemma {name} : forall st st' p {args}, {hyp} -> Legislator p -> {pre} -> TakeEq p ({ev}) st st' -> C_{k} st'.\n"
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
