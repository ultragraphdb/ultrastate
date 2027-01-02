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

Lemma Domain_read_Node : forall (s : Node),
NodeOK s <-> (0 <= now s <= 100 /\ (0 <= holder s <= 1 \/ holder s = (-1)) /\ 0 <= deadline s <= 110).
Proof.
  intros s. unfold_domains. cbn. domain_script.
Qed.

Lemma Domain_read_Grant : forall (rec_val : Grant),
GrantOK rec_val <-> (0 <= client rec_val <= 1 /\ 0 <= until rec_val <= 110).
Proof.
  intros rec_val. unfold_domains. cbn. domain_script.
Qed.

Lemma Domain_read_EventOK : forall (e : Event),
EventOK e <-> (match e with | Tick a_time => 0 <= a_time <= 100 | Acquire a_client => 0 <= a_client <= 1 | Release a_client => 0 <= a_client <= 1 end).
Proof.
  intros e. destruct e; unfold_domains; cbn; domain_script.
Qed.

