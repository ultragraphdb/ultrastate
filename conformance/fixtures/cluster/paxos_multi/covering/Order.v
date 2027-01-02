(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
* 
* Licensed under the Apache License, Version 2.0 (the "License").
* SPDX-License-Identifier: Apache-2.0
*)
From Stdlib Require Import ZArith Lia List Bool.
From UltraState Require Import Ranges Majority Update Finite Sequences Tables Cluster Tactic.
From UltraStep Require Import Step.
From UltraCluster Require Import Equal Covering.
From Proof Require Import Spec Exec Covers.
Open Scope Z_scope.

Lemma NodeEq_refl : forall {C : Constants} (a : Node), NodeEq a a.
Proof. unfold NodeEq. eq_refl_script. Qed.

Lemma NodeEq_sym : forall {C : Constants} (a b : Node), NodeEq a b -> NodeEq b a.
Proof. unfold NodeEq. eq_sym_script. Qed.

Lemma NodeEq_trans : forall {C : Constants} (a b c : Node), NodeEq a b -> NodeEq b c -> NodeEq a c.
Proof. unfold NodeEq. eq_trans_script. Qed.

Lemma NodeEq_dec : forall {C : Constants} (a b : Node), NodeEq a b \/ ~ NodeEq a b.
Proof. intros C a b. exact (decides_dec _ _ (NodeEq_ok a b)). Qed.

Lemma Covers_refl : forall {C : Constants} st, Covers st st.
Proof. intros C st. unfold Covers. covers_refl_script (@NodeEq_refl C). Qed.

Lemma Covers_trans : forall {C : Constants} a b c, Covers a b -> Covers b c -> Covers a c.
Proof. intros C a b c. unfold Covers. covers_trans_script (@NodeEq_trans C). Qed.
