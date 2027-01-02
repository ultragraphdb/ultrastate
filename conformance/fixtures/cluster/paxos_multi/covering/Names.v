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
  | TryNewBallot a0 => LocalEventOK (TryNewBallot a0)
  | Propose a0 a1 => LocalEventOK (Propose a0 a1)
  | Forget => LocalEventOK (Forget)
  | EvNextBallot a0 a1 a2 => MessageOK (NextBallot a0 a1 a2)
  | EvLastVote a0 a1 a2 a3 a4 => MessageOK (LastVote a0 a1 a2 a3 a4)
  | EvBeginBallot a0 a1 a2 a3 a4 => MessageOK (BeginBallot a0 a1 a2 a3 a4)
  | EvVoted a0 a1 a2 a3 => MessageOK (Voted a0 a1 a2 a3)
  | EvSuccess a0 a1 a2 => MessageOK (Success a0 a1 a2)
  end.

Ltac unfold_spec := repeat (progress unfold Step, InitNode, Owner, Blank, NoVote, NoBallot, NoDecree, Prefix, Quiet, Taken, OliveDay, Send, Reported, Known in *).
Ltac unfold_domains := repeat (progress unfold NodeOK, NoDecree, NoBallot, VoteOK, LocalEventOK, MessageOK, NoNumber, of_message, Assumptions in *).
Ltac unfold_hist := repeat (progress unfold NodeEq in *).
