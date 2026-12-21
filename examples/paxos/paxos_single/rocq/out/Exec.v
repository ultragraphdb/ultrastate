(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
From Stdlib Require Import ZArith Lia List Bool.
From UltraState Require Import Ranges Majority Update Finite Cluster.
From Proof Require Import Spec.
Import ListNotations.
Open Scope Z_scope.

Definition vote_slot_eqb (a b : VoteSlot) : bool :=
  Bool.eqb (got a) (got b) && ((bal a =? bal b) && (dec a =? dec b)).
Definition node_eqb {C : Constants} (a b : Node) : bool :=
  (me a =? me b) && ((outcome a =? outcome b) && ((lastTried a =? lastTried b) && ((prevBal a =? prevBal b) &&
  ((prevDec a =? prevDec b) && ((nextBal a =? nextBal b) && (Status_eqb (status a) (status b) &&
  (forallb (fun x => vote_slot_eqb (prevVotes a x) (prevVotes b x)) (members N) &&
  (forallb (fun x => Bool.eqb (quorum a x) (quorum b x)) (members N) &&
  (forallb (fun x => Bool.eqb (voters a x) (voters b x)) (members N) && (decree a =? decree b)))))))))).
Definition message_eqb (a b : Message) : bool :=
  match a, b with
  | NextBallot a1 a2, NextBallot b1 b2 => (a1 =? b1) && (a2 =? b2)
  | LastVote a1 a2 a3 a4 a5, LastVote b1 b2 b3 b4 b5 =>
      (a1 =? b1) && ((a2 =? b2) && ((a3 =? b3) && ((a4 =? b4) && (a5 =? b5))))
  | BeginBallot a1 a2 a3, BeginBallot b1 b2 b3 => (a1 =? b1) && ((a2 =? b2) && (a3 =? b3))
  | Voted a1 a2 a3, Voted b1 b2 b3 => (a1 =? b1) && ((a2 =? b2) && (a3 =? b3))
  | Success a1 a2, Success b1 b2 => (a1 =? b1) && (a2 =? b2)
  | _, _ => false
  end.
Definition votes_eqb : Z * Z -> Z * Z -> bool := pair_eqb Z.eqb Z.eqb.

Section Exec.
Context {C : Constants}.

(* A state whose sets are lists, and the state of the specification it stands for. *)
Record StateX := mkStateX { nodesX : Z -> Node; netX : list Message; votesX : Z -> list (Z * Z) }.
Definition den (x : StateX) : State :=
  mkState (nodesX x) (fun m => In m (netX x)) (fun p y => In y (votesX x p)).
(* The same state: the same nodes and the same elements in each set. *)
Definition Same (a b : State) : Prop :=
  (forall p, Priest p -> nodes a p = nodes b p) /\ (forall m, net a m <-> net b m) /\
  (forall p, Priest p -> forall y, votes a p y <-> votes b p y).

Definition local_events : list Event :=
  flat_map (fun a => [TryNewBallot a]) (zr 0 MaxBallot) ++
  flat_map (fun a => [SendNextBallot a]) (members N) ++
  flat_map (fun a => [SendBeginBallot a]) (members N) ++
  flat_map (fun a => [SendSuccess a]) (members N) ++
  flat_map (fun a => flat_map (fun b => [StartPolling (mem a) b]) (zr 0 MaxDecree)) (subsets (members N)) ++
  [SendLastVote] ++ [SendVoted] ++ [Succeed] ++ [Forget].

Definition initX : StateX := mkStateX InitNode [] (fun _ => []).
Definition takeX (p : Z) (e : Event) (x : StateX) : list StateX :=
  let r := Step (nodesX x p) e in
  if negb (node_eqb (node r) (nodesX x p)) || negb (forallb (fun m => existsb (message_eqb m) (netX x)) (out r))
  then [mkStateX (upd (nodesX x) p (node r)) (netX x ++ out r)
         (fun q => if negb (prevBal (node r) =? prevBal (nodesX x p))
                   then (if q =? p then votesX x q ++ [(prevBal (node r), prevDec (node r))] else votesX x q)
                   else votesX x q)]
  else [].
Definition nextX (x : StateX) : list StateX := successors N local_events of_message to_of netX takeX x.

Definition ConsistentX (x : StateX) : bool :=
  forallb (fun p => forallb (fun q =>
    negb (negb (outcome (nodesX x p) =? NoDecree) && negb (outcome (nodesX x q) =? NoDecree)) ||
    (outcome (nodesX x p) =? outcome (nodesX x q))) (members N)) (members N).
Definition VotedForX (x : StateX) (a b v : Z) : bool := existsb (votes_eqb (b, v)) (votesX x a).
Definition ChosenAtX (x : StateX) (b v : Z) : bool :=
  existsb (fun Q => majb N (mem Q) && forallb (fun a => negb (mem Q a) || VotedForX x a b v) (members N)) (subsets (members N)).
Definition ChosenX (x : StateX) (v : Z) : bool :=
  ((0 <=? v) && (v <=? MaxDecree)) && existsb (fun b => ChosenAtX x b v) (zr 0 MaxBallot).
Definition OutcomeChosenX (x : StateX) : bool :=
  forallb (fun p => negb (negb (outcome (nodesX x p) =? NoDecree)) || ChosenX x (outcome (nodesX x p))) (members N).
Definition AssumptionsX : bool :=
  ((0 <=? N) && negb (N =? 0)) && ((0 <=? MaxBallot) && ((0 <=? MaxDecree) && Bool.eqb Buggy false)).

(* The proofs that the two forms agree. *)
Lemma Status_eqb_ok : forall a b, decides (a = b) (Status_eqb a b).
Proof. decide_constructors. Qed.
Lemma vote_slot_eqb_ok : forall a b, decides (a = b) (vote_slot_eqb a b).
Proof. unfold vote_slot_eqb. decide_constructors. Qed.
Lemma node_eqb_ok : forall a b, decides (NodeEq a b) (node_eqb a b).
Proof. intros. unfold NodeEq, node_eqb. decide_by ltac:(first [ apply Status_eqb_ok | apply vote_slot_eqb_ok ]). Qed.
Lemma message_eqb_ok : forall a b, decides (a = b) (message_eqb a b).
Proof. decide_constructors. Qed.
Lemma votes_eqb_ok : forall a b, decides (a = b) (votes_eqb a b).
Proof. unfold votes_eqb. repeat first [ apply d_pair | apply d_eq ]. Qed.

Lemma local_events_ok : forall e, LocalEventOK e <-> In e local_events.
Proof.
  intros e. unfold local_events. split.
  - destruct e; simpl LocalEventOK; intros H; try contradiction; unfold Ballot, Decree in *; in_union.
  - intros H. from_union; simpl; in_domains.
Qed.
Lemma guard_ok : forall p e x, let r := Step (nodesX x p) e in
  decides (~ NodeEq (node r) (nodesX x p) \/ ~ (forall m, In m (out r) -> In m (netX x)))
    (negb (node_eqb (node r) (nodesX x p)) || negb (forallb (fun m => existsb (message_eqb m) (netX x)) (out r))).
Proof.
  intros. apply d_or; apply d_not; [apply node_eqb_ok|]. apply d_all_in. intros. apply d_in, message_eqb_ok.
Qed.

Theorem init_ok : Init (den initX) /\ forall st, Init st -> Same st (den initX).
Proof.
  split; [unfold Init; simpl; conjuncts; auto|]. unfold Init, Same. simpl. intros st H.
  repeat match goal with H : _ /\ _ |- _ => destruct H end. conjuncts; initial.
Qed.
(* Every listed successor is one. *)
Lemma take_sound : forall p e x y, In y (takeX p e x) -> Take p e (den x) (den y).
Proof.
  intros p e x y H. unfold takeX in H.
  destruct (_ || _) eqn:G in H; [|destruct H]. apply (guard_ok p e x) in G. destruct H as [<-|[]].
  unfold Take. split; [exact G|]. simpl. conjuncts; intros; [reflexivity | ..]; same_elements e.
Qed.
(* No other is one. *)
Lemma take_complete : forall p e x st, Take p e (den x) st -> exists y, In y (takeX p e x) /\ Same st (den y).
Proof.
  intros p e x st [G E]. unfold takeX. apply (guard_ok p e x) in G. simpl in G. rewrite G.
  eexists. split; [left; reflexivity|]. unfold Same. simpl in *.
  repeat match goal with H : _ /\ _ |- _ => destruct H end.
  conjuncts; intros; match goal with H : forall _, _ |- _ => rewrite H end; [reflexivity | ..]; same_elements e.
Qed.
Theorem next_sound : forall x y, In y (nextX x) -> Next (den x) (den y).
Proof.
  intros x y H. apply successors_in in H. destruct H as [p [Hp [[e [He H]]|[m [Hm [Ht H]]]]]]; exists p; (split; [exact Hp|]).
  - left. exists e. split; [apply local_events_ok, He | apply take_sound, H].
  - right. exists m. split; [exact Hm|]. split; [exact Ht | apply take_sound, H].
Qed.
Theorem next_complete : forall x st, Next (den x) st -> exists y, In y (nextX x) /\ Same st (den y).
Proof.
  intros x st [p [Hp [[e [He H]]|[m [Hm [Ht H]]]]]]; apply take_complete in H; destruct H as [y [Hy HS]]; exists y;
    (split; [apply successors_in; exists p; split; [exact Hp|] | exact HS]).
  - left. exists e. split; [apply local_events_ok, He | exact Hy].
  - right. exists m. auto.
Qed.

Ltac equal := first [ apply votes_eqb_ok | apply message_eqb_ok | apply Status_eqb_ok ].
Ltac decide_prop := decide_by equal.
Theorem Consistent_ok : forall x, decides (Consistent (den x)) (ConsistentX x).
Proof. unfold Consistent, ConsistentX. simpl. decide_prop. Qed.
Theorem OutcomeChosen_ok : forall x, decides (OutcomeChosen (den x)) (OutcomeChosenX x).
Proof.
  unfold OutcomeChosen, OutcomeChosenX, Chosen, ChosenX, ChosenAt, ChosenAtX, VotedFor, VotedForX, Decree, Ballot. simpl.
  decide_prop.
Qed.
Theorem Assumptions_ok : decides Assumptions AssumptionsX.
Proof. unfold Assumptions, AssumptionsX. decide_prop. Qed.
End Exec.
