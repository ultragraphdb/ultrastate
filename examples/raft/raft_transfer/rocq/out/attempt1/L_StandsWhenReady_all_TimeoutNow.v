(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
From Stdlib Require Import ZArith Lia List Bool.
From UltraState Require Import Ranges Majority Update Finite Cluster Tactic.
From Proof Require Import Spec Crush TypeOK_nodes TypeOK_net TypeOK_begun TypeOK_held StandsWhenReady_all.
Import ListNotations.
Open Scope Z_scope.

Lemma L_StandsWhenReady_all_TimeoutNow : forall C : Constants, Assumptions -> forall st st' p b,
  TypeOK_nodes st -> TypeOK_net st -> TypeOK_begun st -> TypeOK_held st -> StandsWhenReady_all st ->
  Server p -> net st (TimeoutNow p b) -> Moves p (EvTimeoutNow p b) st st' -> StandsWhenReady_all st'.
Proof. intros. unfold Assumptions, Moves, TypeOK_nodes, TypeOK_net, TypeOK_begun, TypeOK_held, StandsWhenReady_all in *. crush. Qed.
