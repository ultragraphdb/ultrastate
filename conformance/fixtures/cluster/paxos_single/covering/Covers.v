(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
* 
* Licensed under the Apache License, Version 2.0 (the "License").
* SPDX-License-Identifier: Apache-2.0
*)
From Stdlib Require Import ZArith List Bool.
From UltraState Require Import Ranges Majority Update Finite Sequences Tables Cluster.
From Proof Require Import Spec.
Open Scope Z_scope.

Definition Covers {C : Constants} (st2 st : State) : Prop :=
  (forall q, Member N q -> NodeEq (nodes st2 q) (nodes st q)) /\
  (forall m, net st m -> net st2 m) /\
  (forall q, Member N q -> forall y, votes st2 q y <-> votes st q y).

Definition StateOK {C : Constants} (st : State) : Prop :=
  (forall q, Member N q -> NodeOK (nodes st q)) /\
  (forall m, net st m -> MessageOK m).

Definition Offered {C : Constants} (st : State) (p : Z) (e : Event) : Prop :=
  LocalEventOK e \/ exists m, net st m /\ to_of m = p /\ e = of_message m.

Definition Still {C : Constants} (st : State) : Prop :=
  forall p e, Member N p -> Offered st p e ->
  let r := Step (nodes st p) e in
  NodeEq (node r) (nodes st p) ->
  (forall m, In m (out r) -> net st m) ->
  (forall q, Member N q -> forall x, (match (Corelib.Init.Datatypes.negb (Stdlib.ZArith.BinInt.Z.eqb (Proof.Spec.prevBal (Proof.Spec.node r)) (Proof.Spec.prevBal (Proof.Spec.nodes st p)))) return Prop with | Corelib.Init.Datatypes.true => (match (Stdlib.ZArith.BinInt.Z.eqb q p) return Prop with | Corelib.Init.Datatypes.true => (Corelib.Init.Logic.or (Proof.Spec.votes st q x) (@Corelib.Init.Logic.eq (Corelib.Init.Datatypes.prod Corelib.Numbers.BinNums.Z Corelib.Numbers.BinNums.Z) x (@Corelib.Init.Datatypes.pair Corelib.Numbers.BinNums.Z Corelib.Numbers.BinNums.Z (Proof.Spec.prevBal (Proof.Spec.node r)) (Proof.Spec.prevDec (Proof.Spec.node r))))) | Corelib.Init.Datatypes.false => (Proof.Spec.votes st q x) end) | Corelib.Init.Datatypes.false => (Proof.Spec.votes st q x) end) <-> votes st q x).
