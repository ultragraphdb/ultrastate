(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
* 
* Licensed under the Apache License, Version 2.0 (the "License").
* SPDX-License-Identifier: Apache-2.0
*)
From Stdlib Require Import ZArith Lia List Bool.
From UltraState Require Import Ranges Majority Update Finite Sequences Tables Cluster Tactic.
From UltraStep Require Import Step.
From UltraCluster Require Import Equal Covering.
From Proof Require Import Spec Names Covers.
Open Scope Z_scope.

Lemma Still_all : forall {C : Constants} st, StateOK st -> Still st.
Proof.
  intros C st. unfold Still. still_script unfold_hist.
Qed.
