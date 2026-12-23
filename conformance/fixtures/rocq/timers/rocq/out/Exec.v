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

Section Exec.
Context {C : Constants}.

Definition Node_eqb (a b : Node) : bool :=
  forallb (fun x => due a x =? due b x) (members Slots) && ((first a =? first b) && Bool.eqb (fresh a) (fresh b)).
Definition Message_eqb (a b : Message) : bool :=
  match a, b with
  | Expired a1, Expired b1 => a1 =? b1
  end.

Lemma NodeEq_ok : forall a b, decides (NodeEq a b) (Node_eqb a b).
Proof. intros. unfold NodeEq, Node_eqb. decide_by ltac:(first [ apply d_pair | apply d_list ]). Qed.
Lemma Message_eqb_ok : forall a b, decides (a = b) (Message_eqb a b).
Proof. decide_fields ltac:(first [ apply d_pair | apply d_list ]). Qed.
Ltac equal := first [ apply Message_eqb_ok | apply d_pair | apply d_list ].

(* A state whose sets are lists, and the state of the specification it stands for. *)
Record StateX := mkStateX { tableX : Node }.
Definition den (sx : StateX) : State :=
  mkState (tableX sx).
(* The same state: the same values and the same elements in each set. *)
Definition Same (a b : State) : Prop :=
  (table a = table b).

Definition EventX : list Event :=
  flat_map (fun a1 => flat_map (fun a2 => [Arm a1 a2]) (zr 0 MaxTime)) (members Slots) ++
  flat_map (fun a1 => [Disarm a1]) (members Slots) ++
  flat_map (fun a1 => [Expire a1]) (zr 0 MaxTime).

Definition initX : StateX := mkStateX InitNode.
Definition takeX (e : Event) (sx : StateX) : StateX := mkStateX (node (Step (tableX sx) e)).
Definition nextX (sx : StateX) : list StateX := map (fun e => takeX e sx) EventX.

(* The two forms agree. *)
Lemma EventX_ok : forall e, EventOK e <-> In e EventX.
Proof.
  intros e. unfold EventX. split.
  - destruct e; simpl EventOK; intros H; in_union.
  - intros H. from_union; simpl; in_domains.
Qed.

Theorem init_ok : Init (den initX) /\ forall st, Init st -> Same st (den initX).
Proof. split; [reflexivity | intros st H; exact H]. Qed.
Theorem next_sound : forall sx y, In y (nextX sx) -> Next (den sx) (den y).
Proof.
  intros sx y H. apply in_map_iff in H. destruct H as [e [<- He]]. exists e.
  split; [apply EventX_ok, He | reflexivity].
Qed.
Theorem next_complete : forall sx st, Next (den sx) st -> exists y, In y (nextX sx) /\ Same st (den y).
Proof.
  intros sx st [e [He H]]. exists (takeX e sx). split; [|exact H].
  apply in_map_iff. exists e. split; [reflexivity | apply EventX_ok, He].
Qed.

(* The properties, decided. *)
Definition FirstIsEarliestX (sx : StateX) : bool :=
  negb (fresh (tableX sx)) ||
  existsb (fun x => due (tableX sx) x =? first (tableX sx)) (members Slots) &&
  forallb (fun x0 => first (tableX sx) <=? due (tableX sx) x0) (members Slots).
Theorem FirstIsEarliest_ok : forall sx, decides (FirstIsEarliest (den sx)) (FirstIsEarliestX sx).
Proof. intros. unfold FirstIsEarliest, FirstIsEarliestX. cbn [table den]. decide_by ltac:(first [ equal ]). Qed.
Definition NoneEarlierX (sx : StateX) : bool :=
  forallb (fun x => first (tableX sx) <=? due (tableX sx) x) (members Slots).
Theorem NoneEarlier_ok : forall sx, decides (NoneEarlier (den sx)) (NoneEarlierX sx).
Proof. intros. unfold NoneEarlier, NoneEarlierX. cbn [table den]. decide_by ltac:(first [ apply FirstIsEarliest_ok | equal ]). Qed.
Definition AssumptionsX : bool := ((0 <=? Slots) && negb (Slots =? 0)) && (0 <=? MaxTime).
Theorem Assumptions_ok : decides Assumptions AssumptionsX.
Proof. unfold Assumptions, AssumptionsX. decide_by equal. Qed.

End Exec.
