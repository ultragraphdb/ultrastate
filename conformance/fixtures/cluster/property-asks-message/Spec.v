(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
From Stdlib Require Import ZArith List Bool.
From UltraState Require Import Ranges Majority Update Finite Cluster.
Import ListNotations.
Open Scope Z_scope.

Class Constants := mkConstants { N : Z; MaxBallot : Z; MaxDecree : Z; Buggy : bool }.
Abbreviation Priest := (Member N).

Inductive Status := Idle | Trying | Polling.
Definition Status_eqb (a b : Status) : bool :=
  match a, b with Idle, Idle | Trying, Trying | Polling, Polling => true | _, _ => false end.

Record VoteSlot := mkVoteSlot { got : bool; bal : Z; dec : Z }.
Definition VoteSlot_eqb (a b : VoteSlot) : bool :=
  Bool.eqb (got a) (got b) && ((bal a =? bal b) && (dec a =? dec b)).

Record Node := mkNode {
  me : Z; outcome : Z; lastTried : Z; prevBal : Z; prevDec : Z; nextBal : Z; status : Status;
  prevVotes : Z -> VoteSlot; quorum : Z -> bool; voters : Z -> bool; decree : Z }.

Inductive Message :=
| NextBallot (to : Z) (b : Z)
| LastVote (to : Z) (b : Z) (pst : Z) (vbal : Z) (vdec : Z)
| BeginBallot (to : Z) (b : Z) (d : Z)
| Voted (to : Z) (b : Z) (pst : Z)
| Success (to : Z) (d : Z).

Inductive Event :=
| TryNewBallot (b : Z)
| SendNextBallot (to : Z)
| SendBeginBallot (to : Z)
| SendSuccess (to : Z)
| StartPolling (q : Z -> bool) (d : Z)
| SendLastVote
| SendVoted
| Succeed
| Forget
| EvNextBallot (to : Z) (b : Z)
| EvLastVote (to : Z) (b : Z) (pst : Z) (vbal : Z) (vdec : Z)
| EvBeginBallot (to : Z) (b : Z) (d : Z)
| EvVoted (to : Z) (b : Z) (pst : Z)
| EvSuccess (to : Z) (d : Z).

(* The event that a message arrives as, and the node it is addressed to. *)
Definition of_message (m : Message) : Event :=
  match m with
  | NextBallot a1 a2 => EvNextBallot a1 a2
  | LastVote a1 a2 a3 a4 a5 => EvLastVote a1 a2 a3 a4 a5
  | BeginBallot a1 a2 a3 => EvBeginBallot a1 a2 a3
  | Voted a1 a2 a3 => EvVoted a1 a2 a3
  | Success a1 a2 => EvSuccess a1 a2
  end.
Definition to_of (m : Message) : Z :=
  match m with
  | NextBallot a _ => a
  | LastVote a _ _ _ _ => a
  | BeginBallot a _ _ => a
  | Voted a _ _ => a
  | Success a _ => a
  end.

Record NodeOut := mkOut { node : Node; out : list Message }.

Section Machine.
Context {C : Constants}.

(* SynodPriest *)
Definition NoDecree : Z := -1.
Definition NoBallot : Z := -1.
Definition NoVote : VoteSlot := mkVoteSlot false NoBallot NoDecree.
Definition Owner (b : Z) : Z := b mod N.
Definition Blank (s : Node) : Node :=
  mkNode (me s) (outcome s) (lastTried s) (prevBal s) (prevDec s) (nextBal s) Idle (fun _ => NoVote)
    (fun _ => false) (fun _ => false) NoDecree.
Definition Quiet (s : Node) : NodeOut := mkOut s [].
Definition Send (s : Node) (m : Message) : NodeOut := mkOut s [m].
Definition Senders (s : Node) : Z -> bool := fun x => ((0 <=? x) && (x <=? N - 1)) && got (prevVotes s x).
Definition HasBal (s : Node) (p : Z) : bool := got (prevVotes s p) && negb (bal (prevVotes s p) =? NoBallot).
Definition MaxVoteBal (s : Node) : Z :=
  if existsb (fun p => HasBal s p) (members N)
  then choose (zr 0 MaxBallot)
      (fun x =>
          existsb (fun p0 => HasBal s p0 && (bal (prevVotes s p0) =? x)) (members N) &&
          forallb (fun p1 => negb (HasBal s p1) || (bal (prevVotes s p1) <=? x)) (members N))
  else NoBallot.
Definition MaxVoteDec (s : Node) : Z :=
  let mb := MaxVoteBal s in
  if mb =? NoBallot
  then NoDecree
  else dec
    (prevVotes s
        (choose (members N)
            (fun p =>
                HasBal s p &&
                (bal (prevVotes s p) =? mb) &&
                forallb (fun x => negb (HasBal s x && (bal (prevVotes s x) =? mb))) (members p)))).
Definition Step (s : Node) (e : Event) : NodeOut :=
  match e with
  | TryNewBallot e_b =>
    if (lastTried s <? e_b) && (Owner e_b =? me s)
    then Quiet
        (let t := Blank s in
          mkNode (me t) (outcome t) e_b (prevBal t) (prevDec t) (nextBal t) Trying (prevVotes t) (quorum t)
            (voters t) (decree t))
    else Quiet s
  | SendNextBallot e_to =>
    if Status_eqb (status s) Trying && negb (lastTried s =? NoBallot)
    then Send s (NextBallot e_to (lastTried s))
    else Quiet s
  | EvNextBallot _ e_b =>
    if nextBal s <=? e_b
    then Quiet
        (mkNode (me s) (outcome s) (lastTried s) (prevBal s) (prevDec s) e_b (status s) (prevVotes s) (quorum s)
            (voters s) (decree s))
    else Quiet s
  | SendLastVote =>
    if prevBal s <? nextBal s
    then Send s (LastVote (Owner (nextBal s)) (nextBal s) (me s) (prevBal s) (prevDec s))
    else Quiet s
  | EvLastVote _ e_b e_pst e_vbal e_vdec =>
    if Status_eqb (status s) Trying && (e_b =? lastTried s)
    then Quiet
        (mkNode (me s) (outcome s) (lastTried s) (prevBal s) (prevDec s) (nextBal s) (status s)
            (upd (prevVotes s) e_pst (mkVoteSlot true e_vbal e_vdec)) (quorum s) (voters s) (decree s))
    else Quiet s
  | StartPolling e_q e_d =>
    if Status_eqb (status s) Trying && majb N e_q && subsetb N e_q (Senders s)
    then Quiet
        (mkNode (me s) (outcome s) (lastTried s) (prevBal s) (prevDec s) (nextBal s) Polling (prevVotes s) e_q
            (fun _ => false) (if MaxVoteDec s =? NoDecree then e_d else MaxVoteDec s))
    else Quiet s
  | SendBeginBallot e_to =>
    if Status_eqb (status s) Polling &&
      quorum s e_to &&
      negb (lastTried s =? NoBallot) &&
      negb (decree s =? NoDecree)
    then Send s (BeginBallot e_to (lastTried s) (decree s))
    else Quiet s
  | EvBeginBallot _ e_b e_d =>
    if (Buggy || (e_b =? nextBal s)) && (prevBal s <? e_b)
    then Quiet
        (mkNode (me s) (outcome s) (lastTried s) e_b e_d (nextBal s) (status s) (prevVotes s) (quorum s) (voters s)
            (decree s))
    else Quiet s
  | SendVoted =>
    if negb (prevBal s =? NoBallot) then Send s (Voted (Owner (prevBal s)) (prevBal s) (me s)) else Quiet s
  | EvVoted _ e_b e_pst =>
    if Status_eqb (status s) Polling && (e_b =? lastTried s)
    then Quiet
        (mkNode (me s) (outcome s) (lastTried s) (prevBal s) (prevDec s) (nextBal s) (status s) (prevVotes s)
            (quorum s) (fun x => voters s x || (x =? e_pst)) (decree s))
    else Quiet s
  | Succeed =>
    if Status_eqb (status s) Polling &&
      (outcome s =? NoDecree) &&
      subsetb N (quorum s) (voters s) &&
      negb (decree s =? NoDecree)
    then Quiet
        (mkNode (me s) (decree s) (lastTried s) (prevBal s) (prevDec s) (nextBal s) (status s) (prevVotes s)
            (quorum s) (voters s) (decree s))
    else Quiet s
  | SendSuccess e_to => if negb (outcome s =? NoDecree) then Send s (Success e_to (outcome s)) else Quiet s
  | EvSuccess _ e_d =>
    if outcome s =? NoDecree
    then Quiet
        (mkNode (me s) e_d (lastTried s) (prevBal s) (prevDec s) (nextBal s) (status s) (prevVotes s) (quorum s)
            (voters s) (decree s))
    else Quiet s
  | Forget => Quiet (Blank s)
  end.
Definition InitNode (p : Z) : Node :=
  mkNode p NoDecree NoBallot NoBallot NoDecree NoBallot Idle (fun _ => NoVote) (fun _ => false) (fun _ => false)
    NoDecree.

(* The domains of the fields. *)
Definition VoteSlotOK (a : VoteSlot) : Prop :=
  (got a = true -> (0 <= bal a <= MaxBallot \/ bal a = NoBallot) /\ (0 <= dec a <= MaxDecree \/ dec a = NoDecree)) /\
  (got a = false -> a = NoVote).
Definition NodeOK (a : Node) : Prop :=
  Priest (me a) /\
  (0 <= outcome a <= MaxDecree \/ outcome a = NoDecree) /\
  (0 <= lastTried a <= MaxBallot \/ lastTried a = NoBallot) /\
  (0 <= prevBal a <= MaxBallot \/ prevBal a = NoBallot) /\
  (0 <= prevDec a <= MaxDecree \/ prevDec a = NoDecree) /\
  (0 <= nextBal a <= MaxBallot \/ nextBal a = NoBallot) /\
  (forall x, Priest x -> VoteSlotOK (prevVotes a x)) /\
  (forall x, quorum a x = true -> Priest x) /\
  (forall x, voters a x = true -> Priest x) /\
  (0 <= decree a <= MaxDecree \/ decree a = NoDecree).
Definition MessageOK (m : Message) : Prop :=
  match m with
  | NextBallot a1 a2 => Priest a1 /\ 0 <= a2 <= MaxBallot
  | LastVote a1 a2 a3 a4 a5 =>
    Priest a1 /\
    0 <= a2 <= MaxBallot /\
    Priest a3 /\
    (0 <= a4 <= MaxBallot \/ a4 = NoBallot) /\
    (0 <= a5 <= MaxDecree \/ a5 = NoDecree)
  | BeginBallot a1 a2 a3 => Priest a1 /\ 0 <= a2 <= MaxBallot /\ 0 <= a3 <= MaxDecree
  | Voted a1 a2 a3 => Priest a1 /\ 0 <= a2 <= MaxBallot /\ Priest a3
  | Success a1 a2 => Priest a1 /\ 0 <= a2 <= MaxDecree
  end.
Definition LocalEventOK (e : Event) : Prop :=
  match e with
  | TryNewBallot a1 => 0 <= a1 <= MaxBallot
  | SendNextBallot a1 => Priest a1
  | SendBeginBallot a1 => Priest a1
  | SendSuccess a1 => Priest a1
  | StartPolling a1 a2 => SubsetOf (members N) a1 /\ 0 <= a2 <= MaxDecree
  | SendLastVote => True
  | SendVoted => True
  | Succeed => True
  | Forget => True
  | _ => False
  end.
(* Equality of nodes: field by field, a function's values on its domain. *)
Definition NodeEq (a b : Node) : Prop :=
  me a = me b /\
  outcome a = outcome b /\
  lastTried a = lastTried b /\
  prevBal a = prevBal b /\
  prevDec a = prevDec b /\
  nextBal a = nextBal b /\
  status a = status b /\
  (forall x, Priest x -> prevVotes a x = prevVotes b x) /\
  (forall x, Priest x -> quorum a x = quorum b x) /\
  (forall x, Priest x -> voters a x = voters b x) /\
  decree a = decree b.

(* The cluster *)
Record State := mkState { nodes : Z -> Node; net : Message -> Prop; votes : Z -> Z * Z -> Prop }.

Definition Init (st : State) : Prop :=
  (forall q, Priest q -> nodes st q = InitNode q) /\
  (forall m, ~ net st m) /\
  (forall q x, Priest q -> ~ votes st q x).

Definition Take (p : Z) (e : Event) (st st' : State) : Prop :=
  let r := Step (nodes st p) e in
  (~ NodeEq (node r) (nodes st p) \/ ~ (forall m, In m (out r) -> net st m)) /\
  (forall q, nodes st' q = upd (nodes st) p (node r) q) /\
  (forall m, net st' m <-> net st m \/ In m (out r)) /\
  (forall q x,
      votes st' q x <->
        (if negb (prevBal (node r) =? prevBal (nodes st p))
          then if q =? p then votes st q x \/ x = (prevBal (node r), prevDec (node r)) else votes st q x
          else votes st q x)).

Definition Next (st st' : State) : Prop :=
  exists p, Priest p /\
    ((exists e, LocalEventOK e /\ Take p e st st') \/
     (exists m, net st m /\ to_of m = p /\ Take p (of_message m) st st')).

(* SynodCluster *)
Definition Consistent (st : State) : Prop :=
  forall p,
    Priest p ->
    forall q,
      Priest q ->
      outcome (nodes st p) <> NoDecree /\ outcome (nodes st q) <> NoDecree ->
      outcome (nodes st p) = outcome (nodes st q).
(* Voting *)
Definition VotedFor (st : State) (a : Z) (b : Z) (v : Z) : Prop := votes st a (b, v).
Definition ChosenAt (st : State) (b : Z) (v : Z) : Prop :=
  exists Q0, SubsetOf (members N) Q0 /\ majb N Q0 = true /\ (forall a, Priest a -> Q0 a = true -> VotedFor st a b v).
Definition chosen (st : State) (x : Z) : Prop :=
  0 <= x <= MaxDecree /\ (exists b, 0 <= b <= MaxBallot /\ ChosenAt st b x).
(* SynodCluster *)
Definition OutcomeChosen (st : State) : Prop :=
  forall p, Priest p -> outcome (nodes st p) <> NoDecree -> chosen st (outcome (nodes st p)).

Definition Assumptions : Prop := (0 <= N /\ N <> 0) /\ 0 <= MaxBallot /\ 0 <= MaxDecree /\ Buggy = false.

Definition HasMessage (st : State) : Prop := exists m, net st m.

End Machine.

Arguments Owner : simpl never.
Arguments MaxVoteBal : simpl never.
Arguments MaxVoteDec : simpl never.
