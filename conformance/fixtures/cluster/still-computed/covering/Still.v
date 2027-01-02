(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
* 
* Licensed under the Apache License, Version 2.0 (the "License").
* SPDX-License-Identifier: Apache-2.0
*)
From Stdlib Require Import ZArith List Bool.
From UltraState Require Import Ranges Majority Update Finite Sequences Tables Cluster Tactic.
From Proof Require Import Spec Exec Covers.
Open Scope Z_scope.

Lemma Still_computed : forall {C : Constants} sx, stillX sx = true -> Still (den sx).
Proof.
  intros C sx Hstill p e Hp Ho r Hnode Hnet.
  unfold Offered in Ho. cbn [net den] in Ho.
  pose proof (stillX_ok sx Hstill p e Hp Ho Hnode Hnet) as Hok.
  cbn [nodes net full den] in *. cbn [nodesX netX fullX] in Hok.
  repeat match goal with H : _ /\ _ |- _ => destruct H end.
  conjuncts; intros;
    first [ apply iff_sym; eauto
          | symmetry; eauto
          | match goal with H : _ |- _ => apply iff_sym; exact H end
          | match goal with H : _ |- _ => symmetry; exact H end ].
Qed.
