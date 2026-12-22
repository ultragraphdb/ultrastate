(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
From Stdlib Require Import ZArith Lia List Bool Setoid.
From UltraState Require Import Ranges Majority Update Finite Cluster Tactic.
From Proof Require Import Spec Terms Inv TypeOK_table NoneEarlier_all Inv_3 I_TypeOK_table
  I_NoneEarlier_all I_Inv_3 L_TypeOK_table_Arm L_TypeOK_table_Disarm L_TypeOK_table_Expire
  L_NoneEarlier_all_Arm L_NoneEarlier_all_Disarm L_NoneEarlier_all_Expire L_Inv_3_Arm L_Inv_3_Disarm
  L_Inv_3_Expire P_FirstIsEarliest P_NoneEarlier.
Import ListNotations.
Open Scope Z_scope.

Section Safety.
Context {C : Constants}.
Hypothesis HA : Assumptions.
Lemma init_inv : forall st, Init st -> Invariant st.
Proof.
  intros st H. unfold Invariant. conjuncts.
  - apply (I_TypeOK_table C HA st H).
  - apply (I_NoneEarlier_all C HA st H).
  - apply (I_Inv_3 C HA st H).
Qed.
Lemma step_Arm : forall st st' a1 a2,
  Invariant st -> Slot a1 /\ 0 <= a2 <= MaxTime -> Take (Arm a1 a2) st st' -> Invariant st'.
Proof.
  intros st st' a1 a2 H He HM. pose proof H as HI. unfold Invariant in H.
  apart H. unfold Invariant. conjuncts.
  - eapply (L_TypeOK_table_Arm C HA st st' a1 a2); eassumption.
  - eapply (L_NoneEarlier_all_Arm C HA st st' a1 a2); eassumption.
  - eapply (L_Inv_3_Arm C HA st st' a1 a2); eassumption.
Qed.
Lemma step_Disarm : forall st st' a1,
  Invariant st -> Slot a1 -> Take (Disarm a1) st st' -> Invariant st'.
Proof.
  intros st st' a1 H He HM. pose proof H as HI. unfold Invariant in H.
  apart H. unfold Invariant. conjuncts.
  - eapply (L_TypeOK_table_Disarm C HA st st' a1); eassumption.
  - eapply (L_NoneEarlier_all_Disarm C HA st st' a1); eassumption.
  - eapply (L_Inv_3_Disarm C HA st st' a1); eassumption.
Qed.
Lemma step_Expire : forall st st' a1,
  Invariant st -> 0 <= a1 <= MaxTime -> Take (Expire a1) st st' -> Invariant st'.
Proof.
  intros st st' a1 H He HM. pose proof H as HI. unfold Invariant in H.
  apart H. unfold Invariant. conjuncts.
  - eapply (L_TypeOK_table_Expire C HA st st' a1); eassumption.
  - eapply (L_NoneEarlier_all_Expire C HA st st' a1); eassumption.
  - eapply (L_Inv_3_Expire C HA st st' a1); eassumption.
Qed.
Lemma next_inv : forall st st', Invariant st -> Next st st' -> Invariant st'.
Proof.
  intros st st' HI [e [He HT]]. destruct e; simpl in He.
  - eapply (step_Arm st st'); eassumption.
  - eapply (step_Disarm st st'); eassumption.
  - eapply (step_Expire st st'); eassumption.
Qed.
End Safety.

Theorem FirstIsEarliest_safe : forall C : Constants, Assumptions ->
  forall st, Reachable Init Next st -> FirstIsEarliest st.
Proof.
  intros C HA st HR.
  apply (reach_inv Init Next Invariant (init_inv HA) (next_inv HA)) in HR.
  exact (P_FirstIsEarliest C HA st HR).
Qed.

Theorem NoneEarlier_safe : forall C : Constants, Assumptions ->
  forall st, Reachable Init Next st -> NoneEarlier st.
Proof.
  intros C HA st HR.
  apply (reach_inv Init Next Invariant (init_inv HA) (next_inv HA)) in HR.
  exact (P_NoneEarlier C HA st HR).
Qed.
