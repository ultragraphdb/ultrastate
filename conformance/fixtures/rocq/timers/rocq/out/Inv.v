(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
From Stdlib Require Import ZArith Lia List Bool Setoid.
From UltraState Require Import Ranges Majority Update Finite Cluster Tactic.
From Proof Require Import Spec TypeOK_table NoneEarlier_all Inv_3.
Import ListNotations.
Open Scope Z_scope.

(* The whole invariant. *)
Definition Invariant {C : Constants} (st : State) : Prop := TypeOK_table st /\ NoneEarlier_all st /\
  Inv_3 st.
