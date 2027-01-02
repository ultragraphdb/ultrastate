(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
* 
* Licensed under the Apache License, Version 2.0 (the "License").
* SPDX-License-Identifier: Apache-2.0
*)
From Stdlib Require Import ZArith List Bool.
From UltraState Require Import Ranges Majority Update Finite Sequences Tables Cluster.
From Proof Require Import Spec Names NodeEq_TryNewBallot NodeEq_Propose NodeEq_Forget NodeEq_EvNextBallot NodeEq_EvLastVote NodeEq_EvBeginBallot NodeEq_EvVoted NodeEq_EvSuccess.
Open Scope Z_scope.

Lemma Step_NodeEq : forall {C : Constants} (s t : Node) (e : Event),
  Assumptions -> NodeOK s -> EventDomain e -> NodeEq s t ->
  NodeEq (node (Step s e)) (node (Step t e)) /\ out (Step s e) = out (Step t e).
Proof.
  intros C s t e HA Hok He Hne. destruct e; cbn [EventDomain] in He;
  [ apply Step_NodeEq_TryNewBallot; assumption | apply Step_NodeEq_Propose; assumption | apply Step_NodeEq_Forget; assumption | apply Step_NodeEq_EvNextBallot; assumption | apply Step_NodeEq_EvLastVote; assumption | apply Step_NodeEq_EvBeginBallot; assumption | apply Step_NodeEq_EvVoted; assumption | apply Step_NodeEq_EvSuccess; assumption ].
Qed.
