(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
(* The invariant holds initially. *)
From Stdlib Require Import ZArith Lia.
From Proof Require Import Spec Inv.
Open Scope Z_scope.

Lemma I_Invariant : forall C : Constants, Assumptions -> forall st, Init st -> Invariant st.
Proof.
  intros C HA st [Hs Hg]. unfold Assumptions in HA.
  unfold Invariant, TypeOK, NodeOK, DeadlineNear, GrantsCovered. rewrite Hs. simpl.
  repeat split; try lia; intros; exfalso; eapply Hg; eassumption.
Qed.
