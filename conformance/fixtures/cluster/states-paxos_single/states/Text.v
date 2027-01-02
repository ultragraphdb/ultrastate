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

#[local] Instance sizes' : Constants := mkConstants 3 1 1 false.

Record Node' := mkNode' { me' : Z; outcome' : Z; lastTried' : Z; prevBal' : Z; prevDec' : Z; nextBal' : Z; status' : Status; prevVotes' : Z -> VoteSlot; quorum' : Bits; voters' : Bits; decree' : Z }.
Definition read_Node' (n : Node') : Node :=
  mkNode (me' n) (outcome' n) (lastTried' n) (prevBal' n) (prevDec' n) (nextBal' n) (status' n) (prevVotes' n) (holds (quorum' n)) (holds (voters' n)) (decree' n).

Definition L1' := list VoteSlot.
Definition N1' : L1' := [].
Definition C1' (a : VoteSlot) (r : L1') : L1' := cons a r.
Definition L2' := list Node'.
Definition N2' : L2' := [].
Definition C2' (a : Node') (r : L2') : L2' := cons a r.
Definition L3' := list Message.
Definition N3' : L3' := [].
Definition C3' (a : Message) (r : L3') : L3' := cons a r.
Definition L4' := list (Z * Z).
Definition N4' : L4' := [].
Definition C4' (a : Z) (b : Z) (r : L4') : L4' := cons (a, b) r.
Definition L5' := list L4'.
Definition N5' : L5' := [].
Definition C5' (a : L4') (r : L5') : L5' := cons a r.

Definition f_Node_prevVotes' (d : VoteSlot) (xs : L1') (x : Z) : VoteSlot := look d 0 (d :: xs) x.

Inductive State' := state' (n0 : Node') (ns : L2') (ms : L3') (h0 : L5').
Definition read' (w : State') : StateX :=
  match w with
  | state' n0 ns ms h0 => mkStateX (fun q => read_Node' (look n0 0 (n0 :: ns) q)) ms (fun q0 => (look [] 0 h0 q0))
  end.

Inductive H_votes' := Kept_votes' | Now_votes' (v : L5').
Inductive Changes' := NoMore' | Change' (p : Z) (n : Node') (sent : L3') (d0 : H_votes') (rest : Changes').
Fixpoint after' (x : StateX) (d : Changes') : list StateX :=
  match d with
  | NoMore' => []
  | Change' p n sent d0 rest => mkStateX (upd (nodesX x) p (read_Node' n)) (netX x ++ sent) (match d0 with Kept_votes' => votesX x | Now_votes' v => (fun q0 => (look [] 0 v q0)) end) :: after' x rest
  end.

Definition inside_VoteSlot' (a : VoteSlot) : bool := (negb (got a) || ((((0 <=? (bal a)) && ((bal a) <=? 1)) || ((bal a) =? (-1))) && (((0 <=? (dec a)) && ((dec a) <=? 1)) || ((dec a) =? (-1))))) && (negb (negb (got a)) || VoteSlot_eqb a NoVote).
Lemma inside_VoteSlot_ok : forall a, decides (VoteSlotOK a) (inside_VoteSlot' a).
Proof. intros a. unfold VoteSlotOK, inside_VoteSlot'. written_by ltac:(first [ apply VoteSlot_eqb_ok | fail ]). Qed.

Definition inside_Message' (m : Message) : bool :=
  match m with
  | NextBallot a0 a1 => (((0 <=? a0) && (a0 <=? 2)) && ((0 <=? a1) && (a1 <=? 1)))
  | LastVote a0 a1 a2 a3 a4 => (((0 <=? a0) && (a0 <=? 2)) && (((0 <=? a1) && (a1 <=? 1)) && (((0 <=? a2) && (a2 <=? 2)) && ((((0 <=? a3) && (a3 <=? 1)) || (a3 =? (-1))) && (((0 <=? a4) && (a4 <=? 1)) || (a4 =? (-1)))))))
  | BeginBallot a0 a1 a2 => (((0 <=? a0) && (a0 <=? 2)) && (((0 <=? a1) && (a1 <=? 1)) && ((0 <=? a2) && (a2 <=? 1))))
  | Voted a0 a1 a2 => (((0 <=? a0) && (a0 <=? 2)) && (((0 <=? a1) && (a1 <=? 1)) && ((0 <=? a2) && (a2 <=? 2))))
  | Success a0 a1 => (((0 <=? a0) && (a0 <=? 2)) && ((0 <=? a1) && (a1 <=? 1)))
  end.
Lemma inside_Message_ok : forall m, decides (MessageOK m) (inside_Message' m).
Proof. intros m. destruct m; unfold MessageOK, inside_Message'; written_by ltac:(first [ apply inside_VoteSlot_ok ]). Qed.

Definition inside_Node' (n : Node') : bool :=
  (((0 <=? (me' n)) && ((me' n) <=? 2)) && ((((0 <=? (outcome' n)) && ((outcome' n) <=? 1)) || ((outcome' n) =? (-1))) && ((((0 <=? (lastTried' n)) && ((lastTried' n) <=? 1)) || ((lastTried' n) =? (-1))) && ((((0 <=? (prevBal' n)) && ((prevBal' n) <=? 1)) || ((prevBal' n) =? (-1))) && ((((0 <=? (prevDec' n)) && ((prevDec' n) <=? 1)) || ((prevDec' n) =? (-1))) && ((((0 <=? (nextBal' n)) && ((nextBal' n) <=? 1)) || ((nextBal' n) =? (-1))) && ((forallb (fun x_0 => (inside_VoteSlot' ((prevVotes' n) x_0))) (zr 0 2)) && ((bits_within 0 2 (quorum' n)) && ((bits_within 0 2 (voters' n)) && (((0 <=? (decree' n)) && ((decree' n) <=? 1)) || ((decree' n) =? (-1)))))))))))).
Lemma inside_Node_ok : forall n, decides (NodeOK (read_Node' n)) (inside_Node' n).
Proof. intros n. unfold NodeOK, inside_Node', read_Node'. cbn. written_by ltac:(first [ apply inside_VoteSlot_ok ]). Qed.

Definition inside' (w : State') : bool :=
  match w with
  | state' n0 ns ms h0 => ((forallb (fun q => inside_Node' (look n0 0 (n0 :: ns) q)) (members N)) && ((forallb inside_Message' ms) && (forallb (fun q0 => (all2 (fun a b => ((0 <=? a) && (a <=? 1)) && ((0 <=? b) && (b <=? 1))) (look [] 0 h0 q0))) (zr 0 2))))
  end.

Theorem inside_ok : forall w, decides (StateXOK (read' w)) (inside' w).
Proof.
  intros w. destruct w. unfold StateXOK, read', inside'. cbn.
  unfold members. written_by ltac:(first [ apply inside_Node_ok | apply inside_Message_ok | apply inside_VoteSlot_ok ]).
Qed.

Definition node_eqb' (a b : Node) : bool :=
  if (me a =? me b) then if (outcome a =? outcome b) then if (lastTried a =? lastTried b) then if (prevBal a =? prevBal b) then if (prevDec a =? prevDec b) then if (nextBal a =? nextBal b) then if (Status_eqb (status a) (status b)) then if (every (fun x => VoteSlot_eqb (prevVotes a x) (prevVotes b x)) (zr 0 2)) then if (every (fun x => Bool.eqb (quorum a x) (quorum b x)) (zr 0 2)) then if (every (fun x => Bool.eqb (voters a x) (voters b x)) (zr 0 2)) then if (decree a =? decree b) then true else false else false else false else false else false else false else false else false else false else false else false.

Lemma node_eqb'_ok : forall a b, node_eqb' a b = true -> NodeEq a b.
Proof.
  intros a b H. unfold node_eqb' in H. unfold NodeEq.
  lazymatch type of H with (if ?c then _ else false) = true => destruct c eqn:H0; [ cbn in H | discriminate ] end.
  lazymatch type of H with (if ?c then _ else false) = true => destruct c eqn:H1; [ cbn in H | discriminate ] end.
  lazymatch type of H with (if ?c then _ else false) = true => destruct c eqn:H2; [ cbn in H | discriminate ] end.
  lazymatch type of H with (if ?c then _ else false) = true => destruct c eqn:H3; [ cbn in H | discriminate ] end.
  lazymatch type of H with (if ?c then _ else false) = true => destruct c eqn:H4; [ cbn in H | discriminate ] end.
  lazymatch type of H with (if ?c then _ else false) = true => destruct c eqn:H5; [ cbn in H | discriminate ] end.
  lazymatch type of H with (if ?c then _ else false) = true => destruct c eqn:H6; [ cbn in H | discriminate ] end.
  lazymatch type of H with (if ?c then _ else false) = true => destruct c eqn:H7; [ cbn in H | discriminate ] end.
  lazymatch type of H with (if ?c then _ else false) = true => destruct c eqn:H8; [ cbn in H | discriminate ] end.
  lazymatch type of H with (if ?c then _ else false) = true => destruct c eqn:H9; [ cbn in H | discriminate ] end.
  lazymatch type of H with (if ?c then _ else false) = true => destruct c eqn:H10; [ cbn in H | discriminate ] end.
  conjuncts; [ exact (proj1 (Z.eqb_eq _ _) H0)
    | exact (proj1 (Z.eqb_eq _ _) H1)
    | exact (proj1 (Z.eqb_eq _ _) H2)
    | exact (proj1 (Z.eqb_eq _ _) H3)
    | exact (proj1 (Z.eqb_eq _ _) H4)
    | exact (proj1 (Z.eqb_eq _ _) H5)
    | exact (proj2 (Status_eqb_ok _ _) H6)
    | intros x Hx; rewrite every_in in H7; cbv beta in H7; exact (proj2 (VoteSlot_eqb_ok _ _) (H7 x ltac:(first [ apply members_in; exact Hx | apply zr_in; unfold Member in *; cbn in *; lia ])))
    | intros x Hx; rewrite every_in in H8; cbv beta in H8; exact (eqb_prop _ _ (H8 x ltac:(first [ apply members_in; exact Hx | apply zr_in; unfold Member in *; cbn in *; lia ])))
    | intros x Hx; rewrite every_in in H9; cbv beta in H9; exact (eqb_prop _ _ (H9 x ltac:(first [ apply members_in; exact Hx | apply zr_in; unfold Member in *; cbn in *; lia ])))
    | exact (proj1 (Z.eqb_eq _ _) H10) ].
Qed.

Lemma node_eq_sym' : forall a b, NodeEq a b -> NodeEq b a.
Proof.
  intros a b H. unfold NodeEq in *.
  repeat match goal with K : _ /\ _ |- _ => destruct K end.
  conjuncts; intros; first [ symmetry; eauto | match goal with K : _ |- _ => symmetry; exact K end ].
Qed.

Definition state_same' (a b : StateX) : bool :=
  ((every (fun q => node_eqb' (nodesX a q) (nodesX b q)) (members N)) && ((alike Message_eqb (netX a) (netX b)) && (every (fun q0 => (alike (pair_eqb Z.eqb Z.eqb) (votesX a q0) (votesX b q0))) (zr 0 2)))).

Definition state_rel' (a b : StateX) : Prop :=
  (forall q, Member N q -> NodeEq (nodesX a q) (nodesX b q)) /\
  (forall m, In m (netX a) <-> In m (netX b)) /\
  (forall q0, 0 <= q0 <= 2 -> (forall y, In y (votesX a q0) <-> In y (votesX b q0))).

Lemma state_same'_ok : forall a b, state_same' a b = true -> state_rel' a b.
Proof.
  intros a b H. unfold state_same' in H. unfold state_rel'.
  apply andb_true_iff in H; destruct H as [Hn H]. apply andb_true_iff in H; destruct H as [Hm Hh0].
  conjuncts; [ intros q Hq; rewrite every_in in Hn; cbv beta in Hn; exact (node_eqb'_ok _ _ (Hn q (proj2 (members_in N q) Hq)))
    | exact (alike_same Message_eqb (fun x y => proj2 (Message_eqb_ok x y)) _ _ Hm)
    | intros q0 Hq0; rewrite every_in in Hh0; cbv beta in Hh0; unfold Member in Hq0; cbn in Hq0; specialize (Hh0 q0 (proj2 (zr_in _ _ _) Hq0)); exact (alike_same (pair_eqb Z.eqb Z.eqb) (fun x y => proj2 ((d_pair Z.eqb Z.eqb d_eq d_eq) x y)) _ _ Hh0) ].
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

Definition truths' (x : StateX) : Truths := (Truth (ConsistentX x) (Truth (OutcomeChosenX x) Told)).
Definition Cases' := @Compare.Cases State' Changes'.
Definition compare' : list Cases' -> Verdict :=
  Compare.compare read' inside' state_same' nextX after' (fun _ => true) truths'.

Theorem agree_means : forall ls n s, compare' ls = Agree n s ->
  n = Z.of_nat (length (flat_map listed ls)) /\
  s = steps read' nextX (flat_map listed ls) /\
  Forall (Agrees read' inside' nextX after' (fun _ => true) truths' state_rel') (flat_map listed ls).
Proof.
  intros ls n s H.
  exact (Compare.compare_agree read' inside' state_same' nextX after' (fun _ => true) truths'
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
