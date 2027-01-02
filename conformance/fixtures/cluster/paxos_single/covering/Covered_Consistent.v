(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
* 
* Licensed under the Apache License, Version 2.0 (the "License").
* SPDX-License-Identifier: Apache-2.0
*)
From Stdlib Require Import ZArith List Bool.
From UltraState Require Import Ranges Majority Update Finite Sequences Tables Cluster Tactic.
From UltraCluster Require Import Covering.
From Proof Require Import Spec Covers.
Open Scope Z_scope.

Lemma Consistent_covered : forall {C : Constants} st st2,
  Covers st2 st -> Consistent st2 -> Consistent st.
Proof.
  intros C st st2 [Hn [Hm Hh]] H.
  unfold Consistent, NoDecree in *.
  covered_script Hn ltac:(unfold NodeEq in *).
Qed.
