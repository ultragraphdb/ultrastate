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

Local Instance _inst : Constants := mkConstants 2 2.

Lemma Step_closed : forall (s : Node) (e : Event),
NodeOK s ->
(LocalEventOK e \/ exists m, MessageOK m /\ e = of_message m) ->
NodeOK (node (Step s e)) /\ Forall MessageOK (out (Step s e)).
Proof.
intros s e Hs He.
destruct He as [He | [m [Hm ->]]]; [destruct e | destruct m]; unfold_spec; unfold_domains; cbn in *; closed_script.
Qed.
