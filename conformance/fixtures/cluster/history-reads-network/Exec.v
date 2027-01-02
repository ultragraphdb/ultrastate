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

Definition Message_eqb (a b : Message) : bool :=
  match a, b with
  | Full a1 a2, Full b1 b2 => (a1 =? b1) && (a2 =? b2)
  end.

Lemma Node_eqb_ok : forall a b, decides (a = b) (Node_eqb a b).
Proof. unfold Node_eqb. decide_fields ltac:(first [ apply d_pair | apply d_list ]). Qed.
Lemma NodeEq_ok : forall a b, decides (NodeEq a b) (Node_eqb a b).
Proof. intros. unfold NodeEq, Node_eqb. decide_by ltac:(first [ apply Node_eqb_ok | apply d_pair | apply d_list ]). Qed.
Lemma Message_eqb_ok : forall a b, decides (a = b) (Message_eqb a b).
Proof. decide_fields ltac:(first [ apply Node_eqb_ok | apply d_pair | apply d_list ]). Qed.
Ltac equal := first [ apply Node_eqb_ok | apply Message_eqb_ok | apply d_pair | apply d_list ].

(* A state whose sets are lists, and the state of the specification it stands for. *)
Record StateX := mkStateX { nodesX : Z -> Node; netX : list Message; fullX : list Z }.
Definition den (sx : StateX) : State :=
  mkState (nodesX sx) (fun y => In y (netX sx)) (fun y => In y (fullX sx)).
(* The same state: the same values and the same elements in each set. *)
Definition Same (a b : State) : Prop :=
  (forall q, Server q -> nodes a q = nodes b q) /\
  (forall y, net a y <-> net b y) /\
  (forall y, full a y <-> full b y).

Definition local_events : list Event :=
  [Tick] ++
  flat_map (fun a1 => [Tell a1]) (members N).

Definition initX : StateX := mkStateX (fun q => InitNode q) [] [].
Definition takeX (p : Z) (e : Event) (sx : StateX) : list StateX :=
  let r := Step (nodesX sx p) e in
  if negb (Node_eqb (node r) (nodesX sx p)) ||
     negb (forallb (fun m => existsb (Message_eqb m) (netX sx)) (out r))
  then [mkStateX (upd (nodesX sx) p (node r)) (netX sx ++ out r)
          match e with
          | Tell _ => if count (nodesX sx p) =? Max then fullX sx ++ [p] else fullX sx
          | _ => fullX sx
          end]
  else [].
Definition nextX (sx : StateX) : list StateX :=
  successors N local_events of_message to_of netX takeX sx.

(* The domain of each variable of StateX, unfolded in State order. *)
Definition StateXOK (sx : StateX) : Prop :=
  (forall q, Server q -> NodeOK (nodesX sx q)) /\
  (forall x, In x (netX sx) -> MessageOK x) /\
  (forall x, In x (fullX sx) -> Server x).

(* The properties, decided. *)
Definition HeardOfFullX (sx : StateX) : bool :=
  forallb (fun p => negb (negb (heard (nodesX sx p) =? Nil)) || (count (nodesX sx (heard (nodesX sx p))) =? Max))
    (members N).
Theorem HeardOfFull_ok : forall sx, decides (HeardOfFull (den sx)) (HeardOfFullX sx).
Proof. intros. unfold HeardOfFull, HeardOfFullX. cbn [nodes net full den]. decide_by ltac:(first [ equal ]). Qed.
Definition FullIsFullX (sx : StateX) : bool :=
  forallb (fun p => negb (existsb (Z.eqb p) (fullX sx)) || (count (nodesX sx p) =? Max)) (members N).
Theorem FullIsFull_ok : forall sx, decides (FullIsFull (den sx)) (FullIsFullX sx).
Proof. intros. unfold FullIsFull, FullIsFullX. cbn [nodes net full den]. decide_by ltac:(first [ apply HeardOfFull_ok | equal ]). Qed.
Definition AssumptionsX : bool := ((0 <=? N) && negb (N =? 0)) && (0 <=? Max).
Theorem Assumptions_ok : decides Assumptions AssumptionsX.
Proof. unfold Assumptions, AssumptionsX. decide_by equal. Qed.

End Exec.
