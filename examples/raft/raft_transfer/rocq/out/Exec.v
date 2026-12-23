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

Definition node_eqb (a b : Node) : bool :=
  (me a =? me b) && ((term a =? term b) && (Bool.eqb (leads a) (leads b) && ((target a =? target b) &&
  Bool.eqb (stand a) (stand b)))).
Definition message_eqb (a b : Message) : bool :=
  match a, b with TimeoutNow a1 a2, TimeoutNow b1 b2 => (a1 =? b1) && (a2 =? b2) end.
Definition begun_eqb : Z * Z * Z -> Z * Z * Z -> bool := pair_eqb (pair_eqb Z.eqb Z.eqb) Z.eqb.
Definition held_eqb : Z * Z -> Z * Z -> bool := pair_eqb Z.eqb Z.eqb.

Section Exec.
Context {C : Constants}.

(* A state whose sets are lists, and the state of the specification it stands for. *)
Record StateX := mkStateX { nodesX : Z -> Node; netX : list Message; begunX : list (Z * Z * Z); heldX : list (Z * Z) }.
Definition den (x : StateX) : State :=
  mkState (nodesX x) (fun m => In m (netX x)) (fun y => In y (begunX x)) (fun y => In y (heldX x)).
(* The same state: the same nodes and the same elements in each set. *)
Definition Same (a b : State) : Prop :=
  (forall p, Server p -> nodes a p = nodes b p) /\ (forall m, net a m <-> net b m) /\
  (forall y, begun a y <-> begun b y) /\ (forall y, held a y <-> held b y).

Definition local_events : list Event :=
  flat_map (fun a => flat_map (fun b => [Raft a b]) bools) (zr 0 MaxTerm) ++
  flat_map (fun a => [Transfer a]) (members N) ++
  flat_map (fun a => [Holds a]) (members N) ++
  [Abort] ++
  [Restart].

Definition initX : StateX := mkStateX InitNode [] [] [].
Definition takeX (p : Z) (e : Event) (x : StateX) : list StateX :=
  let r := Step (nodesX x p) e in
  if negb (node_eqb (node r) (nodesX x p)) || negb (forallb (fun m => existsb (message_eqb m) (netX x)) (out r))
  then [mkStateX (upd (nodesX x) p (node r)) (netX x ++ out r)
         match e with
         | Transfer _ =>
             if negb (target (node r) =? target (nodesX x p))
             then begunX x ++ [(term (node r), p, target (node r))] else begunX x
         | _ => begunX x
         end
         match e with
         | Holds srv => if srv =? target (nodesX x p) then heldX x ++ [(term (nodesX x p), srv)] else heldX x
         | _ => heldX x
         end]
  else [].
Definition nextX (x : StateX) : list StateX := successors N local_events of_message to_of netX takeX x.

Definition EndsWithItsTermX (x : StateX) : bool :=
  forallb (fun p => negb (negb (target (nodesX x p) =? Nil)) ||
    (Bool.eqb (leads (nodesX x p)) true &&
     existsb (begun_eqb (term (nodesX x p), p, target (nodesX x p))) (begunX x))) (members N).
Definition StandsWhenReadyX (x : StateX) : bool :=
  forallb (fun p => negb (Bool.eqb (stand (nodesX x p)) true) ||
    existsb (held_eqb (term (nodesX x p), p)) (heldX x)) (members N).
Definition AssumptionsX : bool :=
  ((0 <=? N) && negb (N =? 0)) && ((0 <=? MaxTerm) && Bool.eqb Buggy false).

(* The proofs that the two forms agree. *)
Lemma node_eqb_ok : forall a b, decides (NodeEq a b) (node_eqb a b).
Proof. intros. unfold NodeEq, node_eqb. repeat first [ apply d_and | apply d_eq | apply d_eq_bool ]. Qed.
Lemma message_eqb_ok : forall a b, decides (a = b) (message_eqb a b).
Proof. decide_constructors. Qed.
Lemma begun_eqb_ok : forall a b, decides (a = b) (begun_eqb a b).
Proof. unfold begun_eqb. repeat first [ apply d_pair | apply d_eq ]. Qed.
Lemma held_eqb_ok : forall a b, decides (a = b) (held_eqb a b).
Proof. unfold held_eqb. repeat first [ apply d_pair | apply d_eq ]. Qed.

Lemma local_events_ok : forall e, LocalEventOK e <-> In e local_events.
Proof.
  intros e. unfold local_events. split.
  - destruct e; simpl LocalEventOK; intros H; try contradiction; in_union.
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

Ltac equal := first [ apply begun_eqb_ok | apply held_eqb_ok | apply message_eqb_ok ].
Ltac decide_prop := decide_by equal.
Theorem EndsWithItsTerm_ok : forall x, decides (EndsWithItsTerm (den x)) (EndsWithItsTermX x).
Proof. unfold EndsWithItsTerm, EndsWithItsTermX. simpl. decide_prop. Qed.
Theorem StandsWhenReady_ok : forall x, decides (StandsWhenReady (den x)) (StandsWhenReadyX x).
Proof. unfold StandsWhenReady, StandsWhenReadyX. simpl. decide_prop. Qed.
Theorem Assumptions_ok : decides Assumptions AssumptionsX.
Proof. unfold Assumptions, AssumptionsX. decide_prop. Qed.
End Exec.
