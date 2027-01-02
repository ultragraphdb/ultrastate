(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
From Stdlib Require Import ZArith Lia List Bool.
From UltraState Require Import Ranges Majority Update Finite Sequences Tables Cluster Tactic.
From UltraCluster Require Import Written Compare.
From Proof Require Import Spec Exec.
Import ListNotations.
Open Scope Z_scope.

#[local] Instance sizes' : Constants := mkConstants 2 2.

Definition L1' := list Node.
Definition N1' : L1' := [].
Definition C1' (a : Node) (r : L1') : L1' := cons a r.
Definition L2' := list Message.
Definition N2' : L2' := [].
Definition C2' (a : Message) (r : L2') : L2' := cons a r.
Definition L3' := list Z.
Definition N3' : L3' := [].
Definition C3' (a : Z) (r : L3') : L3' := cons a r.

Inductive State' := state' (n0 : Node) (ns : L1') (ms : L2') (h0 : L3').
Definition read' (w : State') : StateX :=
  match w with
  | state' n0 ns ms h0 => mkStateX (fun q => look n0 0 (n0 :: ns) q) ms h0
  end.

Inductive H_full' := Kept_full' | Now_full' (v : L3').
Inductive Changes' := NoMore' | Change' (p : Z) (n : Node) (sent : L2') (d0 : H_full') (rest : Changes').
Fixpoint after' (x : StateX) (d : Changes') : list StateX :=
  match d with
  | NoMore' => []
  | Change' p n sent d0 rest => mkStateX (upd (nodesX x) p n) (netX x ++ sent) (match d0 with Kept_full' => fullX x | Now_full' v => v end) :: after' x rest
  end.

Definition inside_Message' (m : Message) : bool :=
  match m with
  | Full a0 a1 => (((0 <=? a0) && (a0 <=? 1)) && ((0 <=? a1) && (a1 <=? 1)))
  end.
Lemma inside_Message_ok : forall m, decides (MessageOK m) (inside_Message' m).
Proof. intros m. destruct m; unfold MessageOK, inside_Message'; written_by ltac:(fail). Qed.

Definition inside_Node' (n : Node) : bool :=
  (((0 <=? (me n)) && ((me n) <=? 1)) && (((0 <=? (count n)) && ((count n) <=? 2)) && (((0 <=? (heard n)) && ((heard n) <=? 1)) || ((heard n) =? (-1))))).
Lemma inside_Node_ok : forall n, decides (NodeOK n) (inside_Node' n).
Proof. intros n. unfold NodeOK, inside_Node'. cbn. written_by ltac:(fail). Qed.

Definition inside' (w : State') : bool :=
  match w with
  | state' n0 ns ms h0 => ((forallb (fun q => inside_Node' (look n0 0 (n0 :: ns) q)) (members N)) && ((forallb inside_Message' ms) && (forallb (fun x => ((0 <=? x) && (x <=? 1))) h0)))
  end.

Theorem inside_ok : forall w, decides (StateXOK (read' w)) (inside' w).
Proof.
  intros w. destruct w. unfold StateXOK, read', inside'. cbn.
  unfold members. written_by ltac:(first [ apply inside_Node_ok | apply inside_Message_ok ]).
Qed.

Definition node_eqb' (a b : Node) : bool :=
  if (me a =? me b) then if (count a =? count b) then if (heard a =? heard b) then true else false else false else false.

Lemma node_eqb'_ok : forall a b, node_eqb' a b = true -> NodeEq a b.
Proof.
  intros a b H. unfold node_eqb' in H. unfold NodeEq.
  lazymatch type of H with (if ?c then _ else false) = true => destruct c eqn:H0; [ cbn in H | discriminate ] end.
  lazymatch type of H with (if ?c then _ else false) = true => destruct c eqn:H1; [ cbn in H | discriminate ] end.
  lazymatch type of H with (if ?c then _ else false) = true => destruct c eqn:H2; [ cbn in H | discriminate ] end.
  conjuncts; [ exact (proj1 (Z.eqb_eq _ _) H0)
    | exact (proj1 (Z.eqb_eq _ _) H1)
    | exact (proj1 (Z.eqb_eq _ _) H2) ].
Qed.

Lemma node_eq_sym' : forall a b, NodeEq a b -> NodeEq b a.
Proof.
  intros a b H. unfold NodeEq in *.
  repeat match goal with K : _ /\ _ |- _ => destruct K end.
  conjuncts; intros; first [ symmetry; exact H | match goal with K : _ |- _ => symmetry; exact K end ].
Qed.

Definition state_same' (a b : StateX) : bool :=
  ((every (fun q => node_eqb' (nodesX a q) (nodesX b q)) (members N)) && ((alike Message_eqb (netX a) (netX b)) && (alike Z.eqb (fullX a) (fullX b)))).

Definition state_rel' (a b : StateX) : Prop :=
  (forall q, Member N q -> NodeEq (nodesX a q) (nodesX b q)) /\
  (forall m, In m (netX a) <-> In m (netX b)) /\
  (forall y, In y (fullX a) <-> In y (fullX b)).

Lemma state_same'_ok : forall a b, state_same' a b = true -> state_rel' a b.
Proof.
  intros a b H. unfold state_same' in H. unfold state_rel'.
  apply andb_true_iff in H; destruct H as [Hn H]. apply andb_true_iff in H; destruct H as [Hm Hh0].
  conjuncts; [ intros q Hq; rewrite every_in in Hn; cbv beta in Hn; exact (node_eqb'_ok _ _ (Hn q (proj2 (members_in N q) Hq)))
    | exact (alike_same Message_eqb (fun x y => proj2 (Message_eqb_ok x y)) _ _ Hm)
    | exact (alike_same Z.eqb (fun x y => proj2 (d_eq x y)) _ _ Hh0) ].
Qed.

Lemma state_rel'_sym : forall a b, state_rel' a b -> state_rel' b a.
Proof.
  intros a b H. unfold state_rel' in *.
  repeat match goal with K : _ /\ _ |- _ => destruct K end.
  conjuncts; intros;
    first [ apply node_eq_sym'; eauto
          | apply iff_sym; eauto
          | symmetry; eauto ].
Qed.

Definition truths' (x : StateX) : Truths := (Truth (HeardOfFullX x) (Truth (FullIsFullX x) Told)).
Definition Cases' := @Compare.Cases State' Changes'.
Definition compare' : list Cases' -> Verdict :=
  Compare.compare read' inside' state_same' nextX after' stillX truths'.

Theorem agree_means : forall ls n s, compare' ls = Agree n s ->
  n = Z.of_nat (length (flat_map listed ls)) /\
  s = steps read' nextX (flat_map listed ls) /\
  Forall (Agrees read' inside' nextX after' stillX truths' state_rel') (flat_map listed ls).
Proof.
  intros ls n s H.
  exact (Compare.compare_agree read' inside' state_same' nextX after' stillX truths'
    state_rel' state_same'_ok state_rel'_sym ls n s H).
Qed.

Theorem agree_inside : forall ls n s, compare' ls = Agree n s ->
  Forall (fun c => let '(w, _, _) := c in StateXOK (read' w)) (flat_map listed ls).
Proof.
  intros ls n s H.
  destruct (agree_means ls n s H) as [_ [_ HF]].
  eapply Forall_impl; [|exact HF].
  intros [[w d] t] HA. destruct HA as [Hi _]. exact (proj2 (inside_ok w) Hi).
Qed.
