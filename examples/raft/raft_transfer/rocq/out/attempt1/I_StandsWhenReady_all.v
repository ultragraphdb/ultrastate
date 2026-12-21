(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
From Stdlib Require Import ZArith Lia List Bool.
From UltraState Require Import Ranges Majority Update Finite Cluster Tactic.
From Proof Require Import Spec Crush StandsWhenReady_all.
Import ListNotations.
Open Scope Z_scope.

Lemma I_StandsWhenReady_all : forall C : Constants, Assumptions -> forall st, Init st -> StandsWhenReady_all st.
Proof. intros. unfold Assumptions, Init, StandsWhenReady_all in *. crush. Qed.
