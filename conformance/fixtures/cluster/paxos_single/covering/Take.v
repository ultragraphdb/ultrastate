(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
* 
* Licensed under the Apache License, Version 2.0 (the "License").
* SPDX-License-Identifier: Apache-2.0
*)
From Stdlib Require Import ZArith Lia List Bool.
From UltraState Require Import Ranges Majority Update Finite Sequences Tables Cluster Tactic.
From UltraStep Require Import Step.
From UltraCluster Require Import Equal Covering.
From Proof Require Import Spec Names Covers Order NodeEq.
Open Scope Z_scope.

Lemma Take_covers : forall {C : Constants} st st2 st' p e,
  Assumptions -> (forall m : Message, net st2 m \/ ~ net st2 m) ->
  StateOK st2 -> Still st2 -> Covers st2 st ->
  Member N p -> Offered st2 p e -> Take p e st st' ->
  (exists st2', Take p e st2 st2' /\ Covers st2' st') \/ Covers st2 st'.
Proof.
  intro C.
  take_covers_script (@Step_NodeEq C) (@NodeEq_dec C) (@NodeEq_sym C) (@NodeEq_trans C)
    ltac:(unfold Take, Covers; cbn [nodes net votes])
    unfold_hist
    ltac:(eexists (mkState (upd (nodes st2) p (node r2)) (fun m => net st2 m \/ In m (out r2)) (fun q x => (match (Corelib.Init.Datatypes.negb (Stdlib.ZArith.BinInt.Z.eqb (Proof.Spec.prevBal (Proof.Spec.node r2)) (Proof.Spec.prevBal (Proof.Spec.nodes st2 p)))) return Prop with | Corelib.Init.Datatypes.true => (match (Stdlib.ZArith.BinInt.Z.eqb q p) return Prop with | Corelib.Init.Datatypes.true => (Corelib.Init.Logic.or (Proof.Spec.votes st2 q x) (@Corelib.Init.Logic.eq (Corelib.Init.Datatypes.prod Corelib.Numbers.BinNums.Z Corelib.Numbers.BinNums.Z) x (@Corelib.Init.Datatypes.pair Corelib.Numbers.BinNums.Z Corelib.Numbers.BinNums.Z (Proof.Spec.prevBal (Proof.Spec.node r2)) (Proof.Spec.prevDec (Proof.Spec.node r2))))) | Corelib.Init.Datatypes.false => (Proof.Spec.votes st2 q x) end) | Corelib.Init.Datatypes.false => (Proof.Spec.votes st2 q x) end)))).
Qed.
