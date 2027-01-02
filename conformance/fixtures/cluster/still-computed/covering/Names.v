(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
* 
* Licensed under the Apache License, Version 2.0 (the "License").
* SPDX-License-Identifier: Apache-2.0
*)
From Stdlib Require Import ZArith Lia List Bool.
From UltraState Require Import Ranges Majority Update Finite Sequences Tables Cluster Tactic.
From UltraStep Require Import Step.
From Proof Require Import Spec.
Open Scope Z_scope.

Definition EventDomain {C : Constants} (e : Event) : Prop :=
  match e with
  | Tick => LocalEventOK (Tick)
  | Tell a0 => LocalEventOK (Tell a0)
  | EvFull a0 a1 => MessageOK (Full a0 a1)
  end.

Ltac unfold_spec := repeat (progress unfold Step, InitNode, Quiet, Send, Nil in *).
Ltac unfold_domains := repeat (progress unfold NodeOK, Nil, LocalEventOK, MessageOK, of_message, Assumptions in *).
Ltac unfold_hist := repeat (progress unfold NodeEq in *).
