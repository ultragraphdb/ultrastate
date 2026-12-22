(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
From Stdlib Require Import ZArith Lia List Bool Setoid.
From UltraState Require Import Ranges Majority Update Finite Cluster Tactic.
From Proof Require Import Spec TypeOK_nodes TypeOK_net TypeOK_full Inv_2 HeardOfFull_all
  FullIsFull_all Inv_5.
Import ListNotations.
Open Scope Z_scope.

(* The whole invariant. *)
Definition Invariant {C : Constants} (st : State) : Prop := TypeOK_nodes st /\ TypeOK_net st /\
  TypeOK_full st /\ Inv_2 st /\ HeardOfFull_all st /\ FullIsFull_all st /\ Inv_5 st.
