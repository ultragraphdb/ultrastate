(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
From Stdlib Require Import ZArith Lia List Bool.
From UltraState Require Import Ranges Majority Update Finite Cluster.
From Proof Require Import Spec Crush Inv TypeOK_nodes TypeOK_net TypeOK_begun TypeOK_held Inv_2 EndsWithItsTerm_all StandsWhenReady_all Inv_5.
Import ListNotations.
Open Scope Z_scope.

From Proof Require Import I_TypeOK_nodes.
From Proof Require Import I_TypeOK_net.
From Proof Require Import I_TypeOK_begun.
From Proof Require Import I_TypeOK_held.
From Proof Require Import I_Inv_2.
From Proof Require Import I_EndsWithItsTerm_all.
From Proof Require Import I_StandsWhenReady_all.
From Proof Require Import I_Inv_5.
From Proof Require Import L_TypeOK_nodes_Raft.
From Proof Require Import L_TypeOK_nodes_Transfer.
From Proof Require Import L_TypeOK_nodes_Holds.
From Proof Require Import L_TypeOK_nodes_Abort.
From Proof Require Import L_TypeOK_nodes_Restart.
From Proof Require Import L_TypeOK_nodes_TimeoutNow.
From Proof Require Import L_TypeOK_net_Raft.
From Proof Require Import L_TypeOK_net_Transfer.
From Proof Require Import L_TypeOK_net_Holds.
From Proof Require Import L_TypeOK_net_Abort.
From Proof Require Import L_TypeOK_net_Restart.
From Proof Require Import L_TypeOK_net_TimeoutNow.
From Proof Require Import L_TypeOK_begun_Raft.
From Proof Require Import L_TypeOK_begun_Transfer.
From Proof Require Import L_TypeOK_begun_Holds.
From Proof Require Import L_TypeOK_begun_Abort.
From Proof Require Import L_TypeOK_begun_Restart.
From Proof Require Import L_TypeOK_begun_TimeoutNow.
From Proof Require Import L_TypeOK_held_Raft.
From Proof Require Import L_TypeOK_held_Transfer.
From Proof Require Import L_TypeOK_held_Holds.
From Proof Require Import L_TypeOK_held_Abort.
From Proof Require Import L_TypeOK_held_Restart.
From Proof Require Import L_TypeOK_held_TimeoutNow.
From Proof Require Import L_Inv_2_Raft.
From Proof Require Import L_Inv_2_Transfer.
From Proof Require Import L_Inv_2_Holds.
From Proof Require Import L_Inv_2_Abort.
From Proof Require Import L_Inv_2_Restart.
From Proof Require Import L_Inv_2_TimeoutNow.
From Proof Require Import L_EndsWithItsTerm_all_Raft.
From Proof Require Import L_EndsWithItsTerm_all_Transfer.
From Proof Require Import L_EndsWithItsTerm_all_Holds.
From Proof Require Import L_EndsWithItsTerm_all_Abort.
From Proof Require Import L_EndsWithItsTerm_all_Restart.
From Proof Require Import L_EndsWithItsTerm_all_TimeoutNow.
From Proof Require Import L_StandsWhenReady_all_Raft.
From Proof Require Import L_StandsWhenReady_all_Transfer.
From Proof Require Import L_StandsWhenReady_all_Holds.
From Proof Require Import L_StandsWhenReady_all_Abort.
From Proof Require Import L_StandsWhenReady_all_Restart.
From Proof Require Import L_StandsWhenReady_all_TimeoutNow.
From Proof Require Import L_Inv_5_Raft.
From Proof Require Import L_Inv_5_Transfer.
From Proof Require Import L_Inv_5_Holds.
From Proof Require Import L_Inv_5_Abort.
From Proof Require Import L_Inv_5_Restart.
From Proof Require Import L_Inv_5_TimeoutNow.

Section Safety.
Context {C : Constants}.
Hypothesis HA : Assumptions.
Lemma init_inv : forall st, Init st -> Invariant st.
Proof.
  intros st H. unfold Invariant. conjuncts.
  - apply (I_TypeOK_nodes C HA st H).
  - apply (I_TypeOK_net C HA st H).
  - apply (I_TypeOK_begun C HA st H).
  - apply (I_TypeOK_held C HA st H).
  - apply (I_Inv_2 C HA st H).
  - apply (I_EndsWithItsTerm_all C HA st H).
  - apply (I_StandsWhenReady_all C HA st H).
  - apply (I_Inv_5 C HA st H).
Qed.
Lemma step_Raft : forall st st' p a b, Invariant st -> Server p -> 0 <= a <= MaxTerm -> Moves p (Raft a b) st st' -> Invariant st'.
Proof.
  intros st st' p a b H Hp He HM. pose proof H as HI. unfold Invariant in H.
  apart H. unfold Invariant. conjuncts.
  - eapply (L_TypeOK_nodes_Raft C HA st st' p a b); eassumption.
  - eapply (L_TypeOK_net_Raft C HA st st' p a b); eassumption.
  - eapply (L_TypeOK_begun_Raft C HA st st' p a b); eassumption.
  - eapply (L_TypeOK_held_Raft C HA st st' p a b); eassumption.
  - eapply (L_Inv_2_Raft C HA st st' p a b); eassumption.
  - eapply (L_EndsWithItsTerm_all_Raft C HA st st' p a b); eassumption.
  - eapply (L_StandsWhenReady_all_Raft C HA st st' p a b); eassumption.
  - eapply (L_Inv_5_Raft C HA st st' p a b); eassumption.
Qed.
Lemma step_Transfer : forall st st' p a, Invariant st -> Server p -> Server a -> Moves p (Transfer a) st st' -> Invariant st'.
Proof.
  intros st st' p a H Hp He HM. pose proof H as HI. unfold Invariant in H.
  apart H. unfold Invariant. conjuncts.
  - eapply (L_TypeOK_nodes_Transfer C HA st st' p a); eassumption.
  - eapply (L_TypeOK_net_Transfer C HA st st' p a); eassumption.
  - eapply (L_TypeOK_begun_Transfer C HA st st' p a); eassumption.
  - eapply (L_TypeOK_held_Transfer C HA st st' p a); eassumption.
  - eapply (L_Inv_2_Transfer C HA st st' p a); eassumption.
  - eapply (L_EndsWithItsTerm_all_Transfer C HA st st' p a); eassumption.
  - eapply (L_StandsWhenReady_all_Transfer C HA st st' p a); eassumption.
  - eapply (L_Inv_5_Transfer C HA st st' p a); eassumption.
Qed.
Lemma step_Holds : forall st st' p a, Invariant st -> Server p -> Server a -> Moves p (Holds a) st st' -> Invariant st'.
Proof.
  intros st st' p a H Hp He HM. pose proof H as HI. unfold Invariant in H.
  apart H. unfold Invariant. conjuncts.
  - eapply (L_TypeOK_nodes_Holds C HA st st' p a); eassumption.
  - eapply (L_TypeOK_net_Holds C HA st st' p a); eassumption.
  - eapply (L_TypeOK_begun_Holds C HA st st' p a); eassumption.
  - eapply (L_TypeOK_held_Holds C HA st st' p a); eassumption.
  - eapply (L_Inv_2_Holds C HA st st' p a); eassumption.
  - eapply (L_EndsWithItsTerm_all_Holds C HA st st' p a); eassumption.
  - eapply (L_StandsWhenReady_all_Holds C HA st st' p a); eassumption.
  - eapply (L_Inv_5_Holds C HA st st' p a); eassumption.
Qed.
Lemma step_Abort : forall st st' p, Invariant st -> Server p -> True -> Moves p (Abort) st st' -> Invariant st'.
Proof.
  intros st st' p H Hp He HM. pose proof H as HI. unfold Invariant in H.
  apart H. unfold Invariant. conjuncts.
  - eapply (L_TypeOK_nodes_Abort C HA st st' p); eassumption.
  - eapply (L_TypeOK_net_Abort C HA st st' p); eassumption.
  - eapply (L_TypeOK_begun_Abort C HA st st' p); eassumption.
  - eapply (L_TypeOK_held_Abort C HA st st' p); eassumption.
  - eapply (L_Inv_2_Abort C HA st st' p); eassumption.
  - eapply (L_EndsWithItsTerm_all_Abort C HA st st' p); eassumption.
  - eapply (L_StandsWhenReady_all_Abort C HA st st' p); eassumption.
  - eapply (L_Inv_5_Abort C HA st st' p); eassumption.
Qed.
Lemma step_Restart : forall st st' p, Invariant st -> Server p -> True -> Moves p (Restart) st st' -> Invariant st'.
Proof.
  intros st st' p H Hp He HM. pose proof H as HI. unfold Invariant in H.
  apart H. unfold Invariant. conjuncts.
  - eapply (L_TypeOK_nodes_Restart C HA st st' p); eassumption.
  - eapply (L_TypeOK_net_Restart C HA st st' p); eassumption.
  - eapply (L_TypeOK_begun_Restart C HA st st' p); eassumption.
  - eapply (L_TypeOK_held_Restart C HA st st' p); eassumption.
  - eapply (L_Inv_2_Restart C HA st st' p); eassumption.
  - eapply (L_EndsWithItsTerm_all_Restart C HA st st' p); eassumption.
  - eapply (L_StandsWhenReady_all_Restart C HA st st' p); eassumption.
  - eapply (L_Inv_5_Restart C HA st st' p); eassumption.
Qed.
Lemma step_TimeoutNow : forall st st' p b, Invariant st -> Server p -> net st (TimeoutNow p b) -> Moves p (EvTimeoutNow p b) st st' -> Invariant st'.
Proof.
  intros st st' p b H Hp He HM. pose proof H as HI. unfold Invariant in H.
  apart H. unfold Invariant. conjuncts.
  - eapply (L_TypeOK_nodes_TimeoutNow C HA st st' p b); eassumption.
  - eapply (L_TypeOK_net_TimeoutNow C HA st st' p b); eassumption.
  - eapply (L_TypeOK_begun_TimeoutNow C HA st st' p b); eassumption.
  - eapply (L_TypeOK_held_TimeoutNow C HA st st' p b); eassumption.
  - eapply (L_Inv_2_TimeoutNow C HA st st' p b); eassumption.
  - eapply (L_EndsWithItsTerm_all_TimeoutNow C HA st st' p b); eassumption.
  - eapply (L_StandsWhenReady_all_TimeoutNow C HA st st' p b); eassumption.
  - eapply (L_Inv_5_TimeoutNow C HA st st' p b); eassumption.
Qed.
Lemma next_inv : forall st st', Invariant st -> Next st st' -> Invariant st'.
Proof.
  intros st st' HI [p [Hp [[e [He HT]] | [m [Hm [Ht HT]]]]]]; apply take_moves in HT.
  - destruct e; simpl in He; try contradiction.
    + eapply (step_Raft st st' p); eassumption.
    + eapply (step_Transfer st st' p); eassumption.
    + eapply (step_Holds st st' p); eassumption.
    + eapply (step_Abort st st' p); eassumption.
    + eapply (step_Restart st st' p); eassumption.
  - destruct m; simpl in Ht; subst; simpl in HT.
    + eapply (step_TimeoutNow st st' p); eassumption.
Qed.
End Safety.

Theorem EndsWithItsTerm_safe : forall C : Constants, Assumptions -> forall st, Reachable Init Next st -> EndsWithItsTerm st.
Proof.
  intros C HA st HR. apply (reach_inv Init Next Invariant (init_inv HA) (next_inv HA)) in HR.
  unfold Invariant in HR. unfold EndsWithItsTerm. apply HR.
Qed.
Theorem StandsWhenReady_safe : forall C : Constants, Assumptions -> forall st, Reachable Init Next st -> StandsWhenReady st.
Proof.
  intros C HA st HR. apply (reach_inv Init Next Invariant (init_inv HA) (next_inv HA)) in HR.
  unfold Invariant in HR. unfold StandsWhenReady. apply HR.
Qed.
