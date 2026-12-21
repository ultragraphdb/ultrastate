# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0

"""The hybrid for paxos_single: SynodInvariant.tla's invariant, written in
Rocq by the translation rules, each conjunct proved preserved per event kind
by the generic tactic. Nothing is dropped; a failing lemma is an open
obligation. Usage: hybrid.py DIR [conjunct ...]"""
import os, re, subprocess, sys, pathlib, time, concurrent.futures as cf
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
(* The library for the history variable and quorum safety: votes only grow,
   so a chosen decree stays chosen; and Safe survives a step that lowers no
   nextBal and adds no vote below the voter's nextBal. *)
Lemma chosen_mono : forall s s2 v, (forall a x, votes s a x -> votes s2 a x) -> Chosen s v -> Chosen s2 v.
Proof.
  unfold Chosen. intros s s2 v H [b [Hb Hm]]. exists b. split; [exact Hb|].
  revert Hm. apply maj_mono. intros q _ Hq. apply H. exact Hq.
Qed.
Lemma safe_stable : forall s s2 b d, Safe s b d ->
  (forall a x, votes s a x -> votes s2 a x) ->
  (forall a, nextBal (nodes s a) <= nextBal (nodes s2 a)) ->
  (forall a x w, votes s2 a (x, w) -> votes s a (x, w) \/ nextBal (nodes s a) <= x) ->
  Safe s2 b d.
Proof.
  intros s s2 b d [Q [Sm [Sp [Sb [c [Sc [Sv Sn]]]]]]] S2 S1 S3.
  exists Q. split; [exact Sm|]. split; [exact Sp|]. split.
  - intros a Ha. specialize (Sb a Ha). specialize (S1 a). lia.
  - exists c. split; [exact Sc|]. split.
    + intros Sc1. destruct (Sv Sc1) as [a [Ha Sva]]. exists a. split; [exact Ha | apply S2; exact Sva].
    + intros a Ha x w Svw Hr. destruct (S3 a x w Svw) as [Ho|Hge].
      * exact (Sn a Ha x w Ho Hr).
      * specialize (Sb a Ha). lia.
Qed.
(* Facts of every step, derived from TakeEq before anything is unfolded:
   votes only grow, nextBal never drops, and a new vote's ballot is at least
   its voter's nextBal. *)
Ltac destruct_all_events := match goal with e : Event |- _ => destruct e end.
Ltac step_cases := intros; destruct_all_events; unfold Step, Quiet, Send, Blank in *; simpl in *;
  repeat match goal with |- context [if ?c then _ else _] => destruct c eqn:? end; simpl in *;
  repeat match goal with H : (_ && _)%bool = true |- _ => apply andb_true_iff in H; destruct H end;
  repeat match goal with H : (_ =? _) = true |- _ => apply Z.eqb_eq in H | H : (_ <? _) = true |- _ => apply Z.ltb_lt in H end;
  try rewrite NoBug in *; simpl in *; try lia.
Lemma step_nextbal : forall s e, nextBal s <= nextBal (node (Step s e)).
Proof. step_cases. Qed.
Lemma step_prevbal : forall s e, prevBal (node (Step s e)) <> prevBal s -> nextBal s <= prevBal (node (Step s e)).
Proof. step_cases. Qed.
Lemma take_facts : forall p e st st', TakeEq p e st st' ->
  (forall a x, votes st a x -> votes st' a x) /\
  (forall a, nextBal (nodes st a) <= nextBal (nodes st' a)) /\
  (forall a x w, votes st' a (x, w) -> votes st a (x, w) \/ nextBal (nodes st a) <= x).
Proof.
  intros p e st st' [Hn [_ Hv]]. split; [|split].
  - intros a x H. apply Hv. destruct (_ && _)%bool; [left|]; exact H.
  - intros a. rewrite Hn. unfold upd. destruct (a =? p) eqn:E; [apply Z.eqb_eq in E; subst; apply step_nextbal | lia].
  - intros a x w H. apply Hv in H. destruct (negb _ && (a =? p))%bool eqn:E; [|left; exact H].
    apply andb_true_iff in E. destruct E as [E1 E2]. apply negb_true_iff, Z.eqb_neq in E1. apply Z.eqb_eq in E2. subst.
    destruct H as [H|H]; [left; exact H|right]. injection H as -> ->. apply step_prevbal. exact E1.
Qed.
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
 "T1": "forall p, Priest p -> NodeOK (nodes st p)",
 "T2": "forall m, net st m -> MessageOK m",
 "T3": "forall a b d, votes st a (b, d) -> Priest a /\\ Ballot b /\\ Decree d",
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
unf = ", ".join(f"C_{k}" for k in keys) + ", TypeOK, Promise, OptB, OptD"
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
                  f"Proof. intros. match goal with HT : TakeEq _ _ _ _ |- _ => pose proof (take_facts _ _ _ _ HT) end.\n"
                  f"  unfold Inv, TakeEq, {unf} in *. crush. Qed.\n")
def run(jobs):
    with cf.ThreadPoolExecutor(max_workers=6) as ex:
        fut = {ex.submit(compile_, n, b): n for n, b in jobs}
        return {fut[f]: f.result() for f in cf.as_completed(fut)}
sel = [k for k in keys if not only or k in only]
jobs = [(f"I_{k}", f"Lemma I_{k} : forall st, Init st -> C_{k} st.\nProof. intros st H. unfold Init, {unf} in *. crush. Qed.\n") for k in sel]
own = lambda k: "TypeOK st" if k == "TypeOK" else f"TypeOK st -> C_{k} st"
jobs += [lemma(f"L_{k}_{kind}", k, kind, own(k)) for k in sel for kind in KINDS]
# The one hand-written proof: S5 at StartPolling rests on the Paxos lemma
# (reports_show_safe) and the library for CHOOSE of a greatest element.
HAND = {"L_S5_StartPolling": (X / "PaxosLemma.v.in").read_text()}
jobs = [(n, HAND.get(n, b)) for n, b in jobs]
keep = set((X / os.environ["OPEN"]).read_text().split()) if os.environ.get("OPEN") else None
if keep is not None: jobs = [j for j in jobs if j[0] in keep]
res = run(jobs)
stage1 = {n for n, (v, _) in res.items() if v == "ok"}
again = [(k, kind) for k in sel for kind in KINDS if f"L_{k}_{kind}" in res and f"L_{k}_{kind}" not in stage1 and f"L_{k}_{kind}" not in HAND]
FIELDS = {"me", "outcome", "lastTried", "prevBal", "prevDec", "nextBal", "status", "prevVotes", "quorum", "voters",
          "decree", "votes", "NextBallot", "LastVote", "BeginBallot", "Voted", "Success"}
FOLDED = {"Promise": {"nextBal", "votes"}, "Safe": {"nextBal", "votes"}, "Chosen": {"votes"}}
def fields(text):
    words = set(re.findall(r"[A-Za-z]+", text))
    return (words & FIELDS) | set().union(*[FOLDED[w] for w in words if w in FOLDED])
def related(k):
    return [j for j in keys if j not in (k, "TypeOK", "T1", "T2", "T3") and fields(C[j]) & fields(C[k])]
print(f"stage 1 (own conjunct and TypeOK): {len(stage1)} of {len(res)} proved; {len(again)} go to the middle stage", flush=True)
mid = run([lemma(f"L_{k}_{kind}", k, kind, " /\\ ".join(["TypeOK st", f"C_{k} st"] + [f"C_{j} st" for j in related(k)])) for k, kind in again])
res.update(mid)
again = [(k, kind) for k, kind in again if mid[f"L_{k}_{kind}"][0] != "ok"]
print(f"middle stage (conjuncts sharing a field): {len(mid) - len(again)} of {len(mid)} proved; {len(again)} go to stage 2", flush=True)
res.update(run([lemma(f"L_{k}_{kind}", k, kind, "Inv st") for k, kind in again]))
for k in keys:
    if only and k not in only: continue
    row = [f"{kind[:9]}={res[f'L_{k}_{kind}'][0]}({res[f'L_{k}_{kind}'][1]}s)" for kind in KINDS if f'L_{k}_{kind}' in res]
    if row: print(f"{k:7} " + " ".join(row), flush=True)
bad = [n for n, (v, _) in res.items() if v != "ok"]
print(f"\n{len(res) - len(bad)} of {len(res)} lemmas proved; open: {sorted(bad) or 'none'}")
