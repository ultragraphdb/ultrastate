(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
(* The states a specification reaches, and the successors of a cluster's
   state as a list. *)
From Stdlib Require Import ZArith List Bool.
From UltraState Require Import Ranges Majority Finite.
Import ListNotations.
Open Scope Z_scope.

(* [](Init /\ [][Next]_vars => P): P holds on every state that Next reaches
   from Init. *)
Inductive Reachable {S : Type} (Init : S -> Prop) (Next : S -> S -> Prop) : S -> Prop :=
| RInit st : Init st -> Reachable Init Next st
| RNext st st' : Reachable Init Next st -> Next st st' -> Reachable Init Next st'.

Lemma reach_inv : forall {S : Type} (Init : S -> Prop) (Next : S -> S -> Prop) (Inv : S -> Prop),
  (forall st, Init st -> Inv st) -> (forall st st', Inv st -> Next st st' -> Inv st') ->
  forall st, Reachable Init Next st -> Inv st.
Proof. intros S Init Next Inv H0 H1 st H. induction H; eauto. Qed.

(* The steps of a cluster of N nodes: a node takes a local event, or a message
   of the network that is addressed to it. take lists the successor of one
   node's event, if it is a step. *)
Section Successors.
Context {X Event Message : Type}.
Variables (N : Z) (local : list Event) (of_message : Message -> Event) (to_of : Message -> Z).
Variables (net : X -> list Message) (take : Z -> Event -> X -> list X).

Definition successors (x : X) : list X :=
  flat_map (fun p => flat_map (fun e => take p e x) local ++
                     flat_map (fun m => if to_of m =? p then take p (of_message m) x else []) (net x)) (members N).

Lemma successors_in : forall x y, In y (successors x) <->
  exists p, Member N p /\ ((exists e, In e local /\ In y (take p e x)) \/
                           (exists m, In m (net x) /\ to_of m = p /\ In y (take p (of_message m) x))).
Proof.
  intros x y. unfold successors. rewrite in_flat_map. split.
  - intros [p [Hp Hy]]. exists p. split; [apply members_in, Hp|]. apply in_app_iff in Hy. destruct Hy as [Hy|Hy].
    + left. apply in_flat_map in Hy. exact Hy.
    + right. apply in_flat_map in Hy. destruct Hy as [m [Hm Hy]]. exists m.
      destruct (to_of m =? p) eqn:E; [|destruct Hy]. apply Z.eqb_eq in E. auto.
  - intros [p [Hp Hy]]. exists p. split; [apply members_in, Hp|]. apply in_app_iff. destruct Hy as [Hy|[m [Hm [Ht Hy]]]].
    + left. apply in_flat_map. exact Hy.
    + right. apply in_flat_map. exists m. split; [exact Hm|]. rewrite (proj2 (Z.eqb_eq _ _) Ht). exact Hy.
Qed.
End Successors.

(* The next state written as sets, and as lists: the same elements, case by
   case. *)
Ltac split_cases := repeat match goal with |- context [if ?c then _ else _] => destruct c end.
Ltac same_elements e := destruct e; split_cases; rewrite ?in_app_iff; simpl; intuition congruence.
(* A state that satisfies Init has the initial nodes and empty sets. *)
Ltac initial :=
  intros; first
    [ solve [ auto ]
    | split; intros; exfalso; first [ contradiction | match goal with H : _ |- _ => solve [ eapply H; eassumption ] end ] ].
(* The next state's value at the indices of the goal, as the action gives it. *)
Ltac rewrite_next := match goal with H : _ |- _ => rewrite H end.
Ltac conjuncts := repeat match goal with |- _ /\ _ => split end.
(* Takes the conjunction H apart, and no other hypothesis. *)
Ltac apart H := repeat match type of H with _ /\ _ => let A := fresh in destruct H as [A H] end.
