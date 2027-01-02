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
    ltac:(unfold Take, Covers; cbn [nodes net full])
    unfold_hist
    ltac:(eexists (mkState (upd (nodes st2) p (node r2)) (fun m => net st2 m \/ In m (out r2)) (fun x => (match e return Prop with | Proof.Spec.Tick => (Proof.Spec.full st2 x) | Proof.Spec.Tell _ => (match (Stdlib.ZArith.BinInt.Z.eqb (Proof.Spec.count (Proof.Spec.nodes st2 p)) (@Proof.Spec.Max C)) return Prop with | Corelib.Init.Datatypes.true => (Corelib.Init.Logic.or (Proof.Spec.full st2 x) (@Corelib.Init.Logic.eq Corelib.Numbers.BinNums.Z x p)) | Corelib.Init.Datatypes.false => (Proof.Spec.full st2 x) end) | Proof.Spec.EvFull _ _ => (Proof.Spec.full st2 x) end)))).
Qed.
