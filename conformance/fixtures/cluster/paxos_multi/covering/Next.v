(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
* 
* Licensed under the Apache License, Version 2.0 (the "License").
* SPDX-License-Identifier: Apache-2.0
*)
From Stdlib Require Import ZArith List Bool.
From UltraState Require Import Ranges Majority Update Finite Sequences Tables Cluster.
From UltraCluster Require Import Covering.
From Proof Require Import Spec Covers Take.
Open Scope Z_scope.

Lemma Next_covers : forall {C : Constants} st st2 st',
  Assumptions -> (forall m : Message, net st2 m \/ ~ net st2 m) ->
  StateOK st2 -> Still st2 -> Covers st2 st -> Next st st' ->
  (exists st2', Next st2 st2' /\ Covers st2' st') \/ Covers st2 st'.
Proof.
  intro C. next_covers_script (@Take_covers C).
Qed.
