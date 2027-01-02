(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
From Stdlib Require Import ZArith Lia List Bool.
From UltraState Require Import Ranges Majority Update Finite Sequences Tables Tactic.
From UltraStep Require Import Step.
From Proof Require Import Spec Names.
Open Scope Z_scope.

Local Instance _inst : Constants := mkConstants 2 10 3 100.

Lemma Step_closed : forall (s : Node) (e : Event),
NodeOK s ->
EventOK e ->
NodeOK (node (Step s e)) /\ Forall GrantOK (out (Step s e)).
Proof.
intros s e Hs He.
destruct e; unfold_spec; unfold_domains; cbn in *; closed_script.
Qed.
