(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
From Stdlib Require Import ZArith List Bool.
From UltraState Require Import Ranges Majority Update Finite Cluster.
Import ListNotations.
Open Scope Z_scope.

(* SynodPriest *)
Class Constants := mkConstants { N : Z; MaxBallot : Z; MaxDecree : Z; Buggy : bool }.

Abbreviation Priest := (Member N).
Definition NoBallot : Z := -1.
Definition NoDecree : Z := -1.

Inductive Status := Idle | Trying | Polling.
Definition Status_eqb (a b : Status) : bool :=
  match a, b with Idle, Idle | Trying, Trying | Polling, Polling => true | _, _ => false end.

Record VoteSlot := mkVoteSlot { got : bool; bal : Z; dec : Z }.
Definition NoVote : VoteSlot := mkVoteSlot false NoBallot NoDecree.

Record Node := mkNode {
  me : Z; outcome : Z; lastTried : Z; prevBal : Z; prevDec : Z; nextBal : Z;
  status : Status; prevVotes : Z -> VoteSlot; quorum : Z -> bool; voters : Z -> bool; decree : Z }.

Inductive Message :=
| NextBallot (to b : Z)
| LastVote (to b pst vbal vdec : Z)
| BeginBallot (to b d : Z)
| Voted (to b pst : Z)
| Success (to d : Z).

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
| EvNextBallot (to b : Z)
| EvLastVote (to b pst vbal vdec : Z)
| EvBeginBallot (to b d : Z)
| EvVoted (to b pst : Z)
| EvSuccess (to d : Z).

Definition of_message (m : Message) : Event :=
  match m with
  | NextBallot a b => EvNextBallot a b
  | LastVote a b c d e => EvLastVote a b c d e
  | BeginBallot a b c => EvBeginBallot a b c
  | Voted a b c => EvVoted a b c
  | Success a b => EvSuccess a b
  end.
Definition to_of (m : Message) : Z :=
  match m with
  | NextBallot a _ | LastVote a _ _ _ _ | BeginBallot a _ _ | Voted a _ _ | Success a _ => a
  end.

Record NodeOut := mkOut { node : Node; out : list Message }.

Section Machine.
Context {C : Constants}.

Definition Ballot (x : Z) : Prop := 0 <= x <= MaxBallot.
Definition Decree (x : Z) : Prop := 0 <= x <= MaxDecree.
Definition OptBallot (x : Z) : Prop := -1 <= x <= MaxBallot.
Definition OptDecree (x : Z) : Prop := -1 <= x <= MaxDecree.
Definition VoteSlotOK (v : VoteSlot) : Prop :=
  OptBallot (bal v) /\ OptDecree (dec v) /\ (got v = false -> bal v = NoBallot /\ dec v = NoDecree).
Definition NodeOK (s : Node) : Prop :=
  Priest (me s) /\ OptDecree (outcome s) /\ OptBallot (lastTried s) /\ OptBallot (prevBal s) /\
  OptDecree (prevDec s) /\ OptBallot (nextBal s) /\ (forall x, Priest x -> VoteSlotOK (prevVotes s x)) /\
  (forall x, quorum s x = true -> Priest x) /\ (forall x, voters s x = true -> Priest x) /\ OptDecree (decree s).
Definition MessageOK (m : Message) : Prop :=
  match m with
  | NextBallot a b => Priest a /\ Ballot b
  | LastVote a b c d e => Priest a /\ Ballot b /\ Priest c /\ OptBallot d /\ OptDecree e
  | BeginBallot a b c => Priest a /\ Ballot b /\ Decree c
  | Voted a b c => Priest a /\ Ballot b /\ Priest c
  | Success a b => Priest a /\ Decree b
  end.
Definition LocalEventOK (e : Event) : Prop :=
  match e with
  | TryNewBallot a => Ballot a
  | SendNextBallot a => Priest a
  | SendBeginBallot a => Priest a
  | SendSuccess a => Priest a
  | StartPolling a b => SubsetOf (members N) a /\ Decree b
  | SendLastVote | SendVoted | Succeed | Forget => True
  | _ => False
  end.
(* Equality of nodes, field by field, a function's values on its domain. *)
Definition NodeEq (a b : Node) : Prop :=
  me a = me b /\ outcome a = outcome b /\ lastTried a = lastTried b /\ prevBal a = prevBal b /\
  prevDec a = prevDec b /\ nextBal a = nextBal b /\ status a = status b /\
  (forall x, Priest x -> prevVotes a x = prevVotes b x) /\ (forall x, Priest x -> quorum a x = quorum b x) /\
  (forall x, Priest x -> voters a x = voters b x) /\ decree a = decree b.

Definition InitNode (p : Z) : Node :=
  mkNode p NoDecree NoBallot NoBallot NoDecree NoBallot Idle (fun _ => NoVote) (fun _ => false) (fun _ => false) NoDecree.
Definition Owner (b : Z) : Z := b mod N.
Definition Senders (s : Node) (p : Z) : bool := got (prevVotes s p).
Definition HasBal (s : Node) (p : Z) : bool := got (prevVotes s p) && negb (bal (prevVotes s p) =? NoBallot).
Definition MaxVoteBal (s : Node) : Z :=
  if existsb (fun p => HasBal s p) (members N)
  then choose (zr 0 MaxBallot) (fun x =>
         existsb (fun p => HasBal s p && (bal (prevVotes s p) =? x)) (members N) &&
         forallb (fun p => negb (HasBal s p) || (bal (prevVotes s p) <=? x)) (members N))
  else NoBallot.
Definition MaxVoteDec (s : Node) : Z :=
  let mb := MaxVoteBal s in
  let top p := HasBal s p && (bal (prevVotes s p) =? mb) in
  if mb =? NoBallot then NoDecree
  else dec (prevVotes s (choose (members N) (fun p => top p && forallb (fun x => negb (top x)) (zr 0 (p - 1))))).
Definition Quiet (s : Node) : NodeOut := mkOut s [].
Definition Send (s : Node) (m : Message) : NodeOut := mkOut s [m].
Definition Blank (s : Node) : Node :=
  mkNode (me s) (outcome s) (lastTried s) (prevBal s) (prevDec s) (nextBal s) Idle (fun _ => NoVote)
         (fun _ => false) (fun _ => false) NoDecree.

Definition Step (s : Node) (e : Event) : NodeOut :=
  match e with
  | TryNewBallot b =>
      if (lastTried s <? b) && (Owner b =? me s)
      then let t := Blank s in
           Quiet (mkNode (me t) (outcome t) b (prevBal t) (prevDec t) (nextBal t) Trying (prevVotes t) (quorum t) (voters t) (decree t))
      else Quiet s
  | SendNextBallot t =>
      if Status_eqb (status s) Trying && negb (lastTried s =? NoBallot)
      then Send s (NextBallot t (lastTried s)) else Quiet s
  | EvNextBallot _ b =>
      if nextBal s <=? b
      then Quiet (mkNode (me s) (outcome s) (lastTried s) (prevBal s) (prevDec s) b (status s) (prevVotes s) (quorum s) (voters s) (decree s))
      else Quiet s
  | SendLastVote =>
      if prevBal s <? nextBal s
      then Send s (LastVote (Owner (nextBal s)) (nextBal s) (me s) (prevBal s) (prevDec s)) else Quiet s
  | EvLastVote _ b pst vb vd =>
      if Status_eqb (status s) Trying && (b =? lastTried s)
      then Quiet (mkNode (me s) (outcome s) (lastTried s) (prevBal s) (prevDec s) (nextBal s) (status s)
                         (upd (prevVotes s) pst (mkVoteSlot true vb vd)) (quorum s) (voters s) (decree s))
      else Quiet s
  | StartPolling q d =>
      if Status_eqb (status s) Trying && majb N q && subsetb N q (Senders s)
      then Quiet (mkNode (me s) (outcome s) (lastTried s) (prevBal s) (prevDec s) (nextBal s) Polling (prevVotes s)
                         q (fun _ => false) (if MaxVoteDec s =? NoDecree then d else MaxVoteDec s))
      else Quiet s
  | SendBeginBallot t =>
      if Status_eqb (status s) Polling && quorum s t && negb (lastTried s =? NoBallot) && negb (decree s =? NoDecree)
      then Send s (BeginBallot t (lastTried s) (decree s)) else Quiet s
  | EvBeginBallot _ b d =>
      if (Buggy || (b =? nextBal s)) && (prevBal s <? b)
      then Quiet (mkNode (me s) (outcome s) (lastTried s) b d (nextBal s) (status s) (prevVotes s) (quorum s) (voters s) (decree s))
      else Quiet s
  | SendVoted =>
      if negb (prevBal s =? NoBallot) then Send s (Voted (Owner (prevBal s)) (prevBal s) (me s)) else Quiet s
  | EvVoted _ b pst =>
      if Status_eqb (status s) Polling && (b =? lastTried s)
      then Quiet (mkNode (me s) (outcome s) (lastTried s) (prevBal s) (prevDec s) (nextBal s) (status s) (prevVotes s)
                         (quorum s) (fun x => voters s x || (x =? pst)) (decree s))
      else Quiet s
  | Succeed =>
      if Status_eqb (status s) Polling && (outcome s =? NoDecree) && subsetb N (quorum s) (voters s) && negb (decree s =? NoDecree)
      then Quiet (mkNode (me s) (decree s) (lastTried s) (prevBal s) (prevDec s) (nextBal s) (status s) (prevVotes s) (quorum s) (voters s) (decree s))
      else Quiet s
  | SendSuccess t =>
      if negb (outcome s =? NoDecree) then Send s (Success t (outcome s)) else Quiet s
  | EvSuccess _ d =>
      if outcome s =? NoDecree
      then Quiet (mkNode (me s) d (lastTried s) (prevBal s) (prevDec s) (nextBal s) (status s) (prevVotes s) (quorum s) (voters s) (decree s))
      else Quiet s
  | Forget => Quiet (Blank s)
  end.

(* SynodCluster *)
Record State := mkState { nodes : Z -> Node; net : Message -> Prop; votes : Z -> Z * Z -> Prop }.

Definition TypeOK (st : State) : Prop :=
  (forall p, Priest p -> NodeOK (nodes st p)) /\
  (forall m, net st m -> MessageOK m) /\
  (forall p a b, Priest p -> votes st p (a, b) -> Ballot a /\ Decree b).

Definition Init (st : State) : Prop :=
  (forall p, Priest p -> nodes st p = InitNode p) /\ (forall m, ~ net st m) /\
  (forall p, Priest p -> forall x, ~ votes st p x).

Definition Take (p : Z) (e : Event) (st st' : State) : Prop :=
  let r := Step (nodes st p) e in
  (~ NodeEq (node r) (nodes st p) \/ ~ (forall m, In m (out r) -> net st m)) /\
  (forall q, nodes st' q = upd (nodes st) p (node r) q) /\
  (forall m, net st' m <-> net st m \/ In m (out r)) /\
  (forall q x, votes st' q x <->
     if negb (prevBal (node r) =? prevBal (nodes st p))
     then (if q =? p then votes st q x \/ x = (prevBal (node r), prevDec (node r)) else votes st q x)
     else votes st q x).

Definition Next (st st' : State) : Prop :=
  exists p, Priest p /\
    ((exists e, LocalEventOK e /\ Take p e st st') \/
     (exists m, net st m /\ to_of m = p /\ Take p (of_message m) st st')).

Definition Consistent (st : State) : Prop :=
  forall p, Priest p -> forall q, Priest q -> outcome (nodes st p) <> NoDecree /\ outcome (nodes st q) <> NoDecree ->
    outcome (nodes st p) = outcome (nodes st q).

(* Voting, with Value <- Decree, Acceptor <- Priest and the majorities as Quorum *)
Definition VotedFor (st : State) (a b v : Z) : Prop := votes st a (b, v).
Definition ChosenAt (st : State) (b v : Z) : Prop :=
  exists Q, SubsetOf (members N) Q /\ majb N Q = true /\ forall a, Priest a -> Q a = true -> VotedFor st a b v.
Definition Chosen (st : State) (v : Z) : Prop := Decree v /\ exists b, Ballot b /\ ChosenAt st b v.
Definition OutcomeChosen (st : State) : Prop :=
  forall p, Priest p -> outcome (nodes st p) <> NoDecree -> Chosen st (outcome (nodes st p)).

(* SynodInvariant *)
Definition Assumptions : Prop := (0 <= N /\ N <> 0) /\ 0 <= MaxBallot /\ 0 <= MaxDecree /\ Buggy = false.
End Machine.
Arguments Owner : simpl never.
Arguments MaxVoteDec : simpl never.
Arguments MaxVoteBal : simpl never.
