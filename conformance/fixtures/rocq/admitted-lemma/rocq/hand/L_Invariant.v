(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
(* The lemma without a proof. *)
From Stdlib Require Import ZArith Lia List Bool.
From UltraState Require Import Tactic.
From Proof Require Import Spec Inv.
Open Scope Z_scope.

Lemma L_Invariant : forall C : Constants, Assumptions ->
  forall st st', Invariant st -> Next st st' -> Invariant st'.
Proof.
Admitted.
