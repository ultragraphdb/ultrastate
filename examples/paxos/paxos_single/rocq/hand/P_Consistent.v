(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
(* Two leaders that know an outcome know the same: at most one decree is chosen. *)
From Stdlib Require Import ZArith Lia List Bool.
From UltraState Require Import Ranges Majority Update Finite Cluster Tactic.
From Proof Require Import Spec Terms Inv TypeOK_votes BeginInv_1 BeginInv_5 VotedInv_2 OutcomeChosen_all.
Import ListNotations.
Open Scope Z_scope.

Section Chosen.
Context {C : Constants}.

(* Two quorums have a member in common. *)
Lemma quorums_meet : forall P Q, 0 <= N -> majb N P = true -> majb N Q = true ->
  exists a, Priest a /\ P a = true /\ Q a = true.
Proof. intros P Q HN HP HQ. exact (majorities_meet N _ _ HN (maj_b N P HP) (maj_b N Q HQ)). Qed.

Variable st : State.
Hypothesis HN : 0 <= N.
Hypothesis Typed : TypeOK_votes st.
Hypothesis Begun : VotedInv_2 st.
Hypothesis One : BeginInv_5 st.
Hypothesis Shown : BeginInv_1 st.

(* The votes at one ballot are for one decree. *)
Lemma one_decree : forall a1 a2 b v w, Priest a1 -> Priest a2 ->
  votes st a1 (b, v) -> votes st a2 (b, w) -> v = w.
Proof.
  intros a1 a2 b v w H1 H2 V1 V2.
  destruct (Begun a1 H1 b v V1) as [t1 [b1 [d1 [M1 [-> ->]]]]].
  destruct (Begun a2 H2 b w V2) as [t2 [b2 [d2 [M2 [-> ->]]]]].
  symmetry. eapply One; eauto.
Qed.

(* A vote at the ballot of a chosen decree, or above it, is for that decree. *)
Lemma votes_agree : forall b v, ChosenAt st b v -> 0 <= b ->
  forall b', 0 <= b' -> b <= b' -> forall a w, Priest a -> votes st a (b', w) -> w = v.
Proof.
  intros b v [P [_ [HP Hv]]] Hb b' Hb'. pattern b'. apply Z_lt_induction; [clear b' Hb'|exact Hb'].
  intros b' IH Hle a w Ha Vw.
  assert (Same : forall x, x = b -> forall q u, Priest q -> votes st q (x, u) -> u = v).
  { intros x -> q u Hq Vu. destruct (quorums_meet P P HN HP HP) as [m [Hm [Hp _]]].
    exact (one_decree q m b u v Hq Hm Vu (Hv m Hm Hp)). }
  destruct (Z.eq_dec b' b) as [E|E]; [exact (Same b' E a w Ha Vw)|].
  destruct (Begun a Ha b' w Vw) as [t [b1 [d1 [M [-> ->]]]]].
  destruct (Shown t b' w M) as [Q [_ [HQ [_ [c [Hc [Hw Hn]]]]]]].
  destruct (quorums_meet P Q HN HP HQ) as [m [Hm [Hp Hq]]].
  pose proof (Hv m Hm Hp) as Vm. destruct (Typed m Hm b v Vm) as [_ Hd].
  assert (Hbc : b <= c).
  { destruct (Z.le_gt_cases b c) as [H|H]; [exact H|]. exfalso.
    exact (Hn b ltac:(lia) m Hm Hq v Hd Vm). }
  destruct (Hw ltac:(lia)) as [q [Hq1 [_ Vq]]].
  exact (IH c ltac:(lia) Hbc q w Hq1 Vq).
Qed.

Lemma one_chosen : forall v w, chosen st v -> chosen st w -> v = w.
Proof.
  intros v w [_ [b [Hb Cv]]] [_ [b' [Hb' Cw]]].
  assert (Votes : forall x u, ChosenAt st x u -> exists a, Priest a /\ votes st a (x, u)).
  { intros x u [Q [_ [HQ Hu]]]. destruct (quorums_meet Q Q HN HQ HQ) as [a [Ha [Hq _]]].
    exists a. split; [exact Ha | exact (Hu a Ha Hq)]. }
  destruct (Z.le_gt_cases b b') as [H|H].
  - destruct (Votes b' w Cw) as [a [Ha Va]].
    symmetry. apply (votes_agree b v Cv ltac:(lia) b' ltac:(lia) H a w Ha Va).
  - destruct (Votes b v Cv) as [a [Ha Va]].
    apply (votes_agree b' w Cw ltac:(lia) b ltac:(lia) ltac:(lia) a v Ha Va).
Qed.
End Chosen.

Lemma P_Consistent : forall C : Constants, Assumptions ->
  forall st, Invariant st -> Consistent st.
Proof.
  intros C HA st HI p Hp q Hq [Np Nq]. unfold Invariant in HI.
  apply (one_chosen st); try tauto; [unfold Assumptions in HA; tauto | |].
  - apply (proj1 (iff_refl (OutcomeChosen_all st)) ltac:(tauto) p Hp Np).
  - apply (proj1 (iff_refl (OutcomeChosen_all st)) ltac:(tauto) q Hq Nq).
Qed.
