(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
(* The specification is not empty: its assumptions can hold, and a step leads
   from the initial state to another one. *)
From Stdlib Require Import ZArith List Lia.
From UltraState Require Import Cluster.
From Proof Require Import Spec.
Import ListNotations.
Open Scope Z_scope.

(* Two clients, of which the first acquires the lease. *)
Definition two_clients : Constants := mkConstants 2 10 3 100.
Definition granted : State := mkState (mkNode 0 0 10) (fun g => g = mkGrant 0 10).

Theorem witness : exists (C : Constants) (st : State),
  Assumptions /\ Reachable Init Next st /\ ~ Init st.
Proof.
  exists two_clients, granted. split; [unfold Assumptions; simpl; lia|]. split.
  - apply RNext with (st := mkState InitNode (fun _ => False)).
    + apply RInit. split; [reflexivity | intros g H; exact H].
    + exists (Acquire 0). split; [unfold EventOK, Client; simpl; lia|]. split; [reflexivity|].
      intros g. simpl. split; [intros ->; auto | intros [H|[H|H]]; [contradiction | auto | contradiction]].
  - intros [H _]. discriminate H.
Qed.
