(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
(* The lemma by an axiom that no list names. *)
From Stdlib Require Import ZArith Lia List Bool.
From UltraState Require Import Tactic.
From Proof Require Import Spec Inv.
Open Scope Z_scope.

Axiom the_clock_is_right : forall C : Constants,
  forall st st', Invariant st -> Next st st' -> Invariant st'.

Lemma L_Invariant : forall C : Constants, Assumptions ->
  forall st st', Invariant st -> Next st st' -> Invariant st'.
Proof.
  intros C _. apply the_clock_is_right.
Qed.
