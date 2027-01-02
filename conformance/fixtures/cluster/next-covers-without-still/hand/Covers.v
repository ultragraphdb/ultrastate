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
  (forall y, full st2 y <-> full st y).

Definition StateOK {C : Constants} (st : State) : Prop :=
  (forall q, Member N q -> NodeOK (nodes st q)) /\
  (forall m, net st m -> MessageOK m).

Definition Offered {C : Constants} (st : State) (p : Z) (e : Event) : Prop :=
  LocalEventOK e \/ exists m, net st m /\ to_of m = p /\ e = of_message m.

Definition Still {C : Constants} (st : State) : Prop := True.
