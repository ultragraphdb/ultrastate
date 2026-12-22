(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
From Stdlib Require Import ZArith Lia List Bool Setoid.
From UltraState Require Import Ranges Majority Update Finite Cluster Tactic.
From Proof Require Import Spec Terms Inv TypeOK_nodes TypeOK_net TypeOK_full Inv_2 HeardOfFull_all
  FullIsFull_all Inv_5 I_TypeOK_nodes I_TypeOK_net I_TypeOK_full I_Inv_2 I_HeardOfFull_all
  I_FullIsFull_all I_Inv_5 L_TypeOK_nodes_Tick L_TypeOK_nodes_Tell L_TypeOK_nodes_Full
  L_TypeOK_net_Tick L_TypeOK_net_Tell L_TypeOK_net_Full L_TypeOK_full_Tick L_TypeOK_full_Tell
  L_TypeOK_full_Full L_Inv_2_Tick L_Inv_2_Tell L_Inv_2_Full L_HeardOfFull_all_Tick
  L_HeardOfFull_all_Tell L_HeardOfFull_all_Full L_FullIsFull_all_Tick L_FullIsFull_all_Tell
  L_FullIsFull_all_Full L_Inv_5_Tick L_Inv_5_Tell L_Inv_5_Full P_HeardOfFull P_FullIsFull.
Import ListNotations.
Open Scope Z_scope.

Section Safety.
Context {C : Constants}.
Hypothesis HA : Assumptions.
Lemma init_inv : forall st, Init st -> Invariant st.
Proof.
  intros st H. unfold Invariant. conjuncts.
  - apply (I_TypeOK_nodes C HA st H).
  - apply (I_TypeOK_net C HA st H).
  - apply (I_TypeOK_full C HA st H).
  - apply (I_Inv_2 C HA st H).
  - apply (I_HeardOfFull_all C HA st H).
  - apply (I_FullIsFull_all C HA st H).
  - apply (I_Inv_5 C HA st H).
Qed.
Lemma step_Tick : forall st st' p,
  Invariant st -> Server p -> True -> Moves p (Tick) st st' -> Invariant st'.
Proof.
  intros st st' p H Hp He HM. pose proof H as HI. unfold Invariant in H.
  apart H. unfold Invariant. conjuncts.
  - eapply (L_TypeOK_nodes_Tick C HA st st' p); eassumption.
  - eapply (L_TypeOK_net_Tick C HA st st' p); eassumption.
  - eapply (L_TypeOK_full_Tick C HA st st' p); eassumption.
  - eapply (L_Inv_2_Tick C HA st st' p); eassumption.
  - eapply (L_HeardOfFull_all_Tick C HA st st' p); eassumption.
  - eapply (L_FullIsFull_all_Tick C HA st st' p); eassumption.
  - eapply (L_Inv_5_Tick C HA st st' p); eassumption.
Qed.
Lemma step_Tell : forall st st' p a1,
  Invariant st -> Server p -> 0 <= a1 <= 0 -> Moves p (Tell a1) st st' -> Invariant st'.
Proof.
  intros st st' p a1 H Hp He HM. pose proof H as HI. unfold Invariant in H.
  apart H. unfold Invariant. conjuncts.
  - eapply (L_TypeOK_nodes_Tell C HA st st' p a1); eassumption.
  - eapply (L_TypeOK_net_Tell C HA st st' p a1); eassumption.
  - eapply (L_TypeOK_full_Tell C HA st st' p a1); eassumption.
  - eapply (L_Inv_2_Tell C HA st st' p a1); eassumption.
  - eapply (L_HeardOfFull_all_Tell C HA st st' p a1); eassumption.
  - eapply (L_FullIsFull_all_Tell C HA st st' p a1); eassumption.
  - eapply (L_Inv_5_Tell C HA st st' p a1); eassumption.
Qed.
Lemma step_Full : forall st st' p a2,
  Invariant st -> Server p -> net st (Full p a2) -> Moves p (EvFull p a2) st st' -> Invariant st'.
Proof.
  intros st st' p a2 H Hp He HM. pose proof H as HI. unfold Invariant in H.
  apart H. unfold Invariant. conjuncts.
  - eapply (L_TypeOK_nodes_Full C HA st st' p a2); eassumption.
  - eapply (L_TypeOK_net_Full C HA st st' p a2); eassumption.
  - eapply (L_TypeOK_full_Full C HA st st' p a2); eassumption.
  - eapply (L_Inv_2_Full C HA st st' p a2); eassumption.
  - eapply (L_HeardOfFull_all_Full C HA st st' p a2); eassumption.
  - eapply (L_FullIsFull_all_Full C HA st st' p a2); eassumption.
  - eapply (L_Inv_5_Full C HA st st' p a2); eassumption.
Qed.
Lemma next_inv : forall st st', Invariant st -> Next st st' -> Invariant st'.
Proof.
  intros st st' HI [p [Hp [[e [He HT]] | [m [Hm [Ht HT]]]]]]; apply take_moves in HT.
  - destruct e; simpl in He; try contradiction.
    + eapply (step_Tick st st' p); eassumption.
    + eapply (step_Tell st st' p); eassumption.
  - destruct m; simpl in Ht; subst; simpl in HT.
    + eapply (step_Full st st' p); eassumption.
Qed.
End Safety.

Theorem HeardOfFull_safe : forall C : Constants, Assumptions ->
  forall st, Reachable Init Next st -> HeardOfFull st.
Proof.
  intros C HA st HR.
  apply (reach_inv Init Next Invariant (init_inv HA) (next_inv HA)) in HR.
  exact (P_HeardOfFull C HA st HR).
Qed.

Theorem FullIsFull_safe : forall C : Constants, Assumptions ->
  forall st, Reachable Init Next st -> FullIsFull st.
Proof.
  intros C HA st HR.
  apply (reach_inv Init Next Invariant (init_inv HA) (next_inv HA)) in HR.
  exact (P_FullIsFull C HA st HR).
Qed.
