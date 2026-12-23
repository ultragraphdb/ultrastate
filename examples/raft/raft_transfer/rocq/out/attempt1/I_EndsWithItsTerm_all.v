(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
From Stdlib Require Import ZArith Lia List Bool.
From UltraState Require Import Ranges Majority Update Finite Cluster Tactic.
From Proof Require Import Spec Crush EndsWithItsTerm_all.
Import ListNotations.
Open Scope Z_scope.

Lemma I_EndsWithItsTerm_all : forall C : Constants, Assumptions -> forall st, Init st -> EndsWithItsTerm_all st.
Proof. intros. unfold Assumptions, Init, EndsWithItsTerm_all in *. crush. Qed.
