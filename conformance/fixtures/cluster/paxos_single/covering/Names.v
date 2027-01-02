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
  | SendNextBallot a0 => LocalEventOK (SendNextBallot a0)
  | SendBeginBallot a0 => LocalEventOK (SendBeginBallot a0)
  | SendSuccess a0 => LocalEventOK (SendSuccess a0)
  | StartPolling a0 a1 => LocalEventOK (StartPolling a0 a1)
  | SendLastVote => LocalEventOK (SendLastVote)
  | SendVoted => LocalEventOK (SendVoted)
  | Succeed => LocalEventOK (Succeed)
  | Forget => LocalEventOK (Forget)
  | EvNextBallot a0 a1 => MessageOK (NextBallot a0 a1)
  | EvLastVote a0 a1 a2 a3 a4 => MessageOK (LastVote a0 a1 a2 a3 a4)
  | EvBeginBallot a0 a1 a2 => MessageOK (BeginBallot a0 a1 a2)
  | EvVoted a0 a1 a2 => MessageOK (Voted a0 a1 a2)
  | EvSuccess a0 a1 => MessageOK (Success a0 a1)
  end.

Ltac unfold_spec := repeat (progress unfold Step, InitNode, Owner, Quiet, Blank, NoVote, NoBallot, NoDecree, Send, Senders, MaxVoteDec, MaxVoteBal, HasBal in *).
Ltac unfold_domains := repeat (progress unfold NodeOK, NoDecree, NoBallot, VoteSlotOK, NoVote, LocalEventOK, MessageOK, of_message, Assumptions in *).
Ltac unfold_hist := repeat (progress unfold NodeEq in *).
