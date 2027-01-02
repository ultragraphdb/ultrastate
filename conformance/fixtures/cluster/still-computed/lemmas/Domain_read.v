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

Lemma Domain_read_Node : forall (s : Node),
NodeOK s <-> (0 <= me s <= 1 /\ 0 <= count s <= 2 /\ (0 <= heard s <= 1 \/ heard s = (-1))).
Proof.
  intros s. unfold_domains. cbn. domain_script.
Qed.

Lemma Domain_read_LocalEventOK : forall (e : Event),
LocalEventOK e <-> (match e with | Tick => True | Tell a_server => 0 <= a_server <= 1 | EvFull _ _ => False end).
Proof.
  intros e. destruct e; unfold_domains; cbn; domain_script.
Qed.

Lemma Domain_read_MessageOK : forall (m : Message),
MessageOK m <-> (match m with | Full a_to a_from => 0 <= a_to <= 1 /\ 0 <= a_from <= 1 end).
Proof.
  intros m. destruct m; unfold_domains; cbn; domain_script.
Qed.

