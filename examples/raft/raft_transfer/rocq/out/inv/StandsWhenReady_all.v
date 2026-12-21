(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
From Stdlib Require Import ZArith Lia List Bool.
From UltraState Require Import Ranges Majority Update Finite Cluster.
From Proof Require Import Spec.
Import ListNotations.
Open Scope Z_scope.

Definition StandsWhenReady_all {C : Constants} (st : State) : Prop :=
  forall p, Server p -> stand (nodes st p) = true -> held st (term (nodes st p), p).
