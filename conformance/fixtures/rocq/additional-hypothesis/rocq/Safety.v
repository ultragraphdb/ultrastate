(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
(* The theorems: each property holds on every reachable state. *)
From Stdlib Require Import ZArith.
From UltraState Require Import Cluster.
From Proof Require Import Spec Inv I_Invariant L_Invariant P_OneHolder.

Lemma invariant_reachable : forall C : Constants, Assumptions ->
  forall st, Reachable Init Next st -> Invariant st.
Proof.
  intros C HA. exact (reach_inv Init Next Invariant (I_Invariant C HA) (L_Invariant C HA)).
Qed.

Theorem OneHolder_safe : forall C : Constants, Assumptions -> (Clients = 1)%Z ->
  forall st, Reachable Init Next st -> OneHolder st.
Proof. intros C HA _ st HR. exact (P_OneHolder C HA st (invariant_reachable C HA st HR)). Qed.

Theorem TypeOK_safe : forall C : Constants, Assumptions ->
  forall st, Reachable Init Next st -> TypeOK st.
Proof. intros C HA st HR. exact (proj1 (invariant_reachable C HA st HR)). Qed.
