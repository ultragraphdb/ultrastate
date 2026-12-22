(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
From Stdlib Require Import ZArith Lia List Bool Setoid.
From UltraState Require Import Ranges Majority Update Finite Cluster Tactic.
From Proof Require Import Spec Terms Crush TypeOK_table.
Import ListNotations.
Open Scope Z_scope.

Lemma I_TypeOK_table : forall C : Constants, Assumptions -> forall st, Init st -> TypeOK_table st.
Proof. intros. unfold Assumptions, Init, TypeOK_table in *. crush. Qed.
