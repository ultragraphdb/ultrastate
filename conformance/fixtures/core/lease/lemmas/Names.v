(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
From Stdlib Require Import ZArith List Bool.
From UltraState Require Import Ranges Majority Update Finite Sequences Tables.
From UltraStep Require Import Step Cover.
From Proof Require Import Spec.
Import ListNotations.
Open Scope Z_scope.

Definition core_Grant_eqb (a b : Grant) : bool := Z.eqb (client a) (client b) && Z.eqb (until a) (until b).
#[global] Instance same_Grant : Same core_Grant_eqb.
Proof. same_script. Qed.

Ltac unfold_spec := repeat (progress unfold Step, InitNode, Quiet, Free, Nil, Drift, Duration in *).
Ltac unfold_domains := repeat (progress unfold NodeOK, MaxTime, Client, Clients, Nil, Duration, EventOK, Assumptions, Drift, GrantOK in *).

Local Instance _inst : Constants := mkConstants 2 10 3 100.

Definition node_eqb (a b : Node) : bool :=
  Z.eqb (now a) (now b) && Z.eqb (holder a) (holder b) && Z.eqb (deadline a) (deadline b).
Definition node_out_eqb (a b : NodeOut) : bool :=
  node_eqb (node a) (node b) && list_eqb core_Grant_eqb (out a) (out b).

Definition keys_Tick : list ((Z * Z)) :=
  flat_map (fun k_now => flat_map (fun ke_time => [(k_now, ke_time)]) (zr 0 100)) (zr 0 100).
Definition matches_Tick (k : (Z * Z)) (c : Node * Event) : bool :=
  let '(k_now, ke_time) := k in
  match snd c with
  | Tick ev_time => Z.eqb (now (fst c)) k_now && Z.eqb ev_time ke_time
  | _ => false
  end.
Definition differ_Tick (c c' : Node * Event) : bool :=
  negb (Z.eqb (holder (fst c)) (holder (fst c'))) && negb (Z.eqb (deadline (fst c)) (deadline (fst c'))).
Definition check_Tick (entry : (Node * Event) * NodeOut) : bool :=
  let '((s, e), r) := entry in node_out_eqb (Step s e) r.

Definition keys_Acquire : list ((((Z * Z) * Z) * Z)) :=
  flat_map (fun k_now => flat_map (fun k_holder => flat_map (fun k_deadline => flat_map (fun ke_client => [(((k_now, k_holder), k_deadline), ke_client)]) (zr 0 1)) (zr 0 110)) ((-1) :: zr 0 1)) (zr 0 100).
Definition matches_Acquire (k : (((Z * Z) * Z) * Z)) (c : Node * Event) : bool :=
  let '(((k_now, k_holder), k_deadline), ke_client) := k in
  match snd c with
  | Acquire ev_client => Z.eqb (now (fst c)) k_now && Z.eqb (holder (fst c)) k_holder && Z.eqb (deadline (fst c)) k_deadline && Z.eqb ev_client ke_client
  | _ => false
  end.
Definition differ_Acquire (c c' : Node * Event) : bool :=
  true.
Definition check_Acquire (entry : (Node * Event) * NodeOut) : bool :=
  let '((s, e), r) := entry in node_out_eqb (Step s e) r.

Definition keys_Release : list ((Z * Z)) :=
  flat_map (fun k_holder => flat_map (fun ke_client => [(k_holder, ke_client)]) (zr 0 1)) ((-1) :: zr 0 1).
Definition matches_Release (k : (Z * Z)) (c : Node * Event) : bool :=
  let '(k_holder, ke_client) := k in
  match snd c with
  | Release ev_client => Z.eqb (holder (fst c)) k_holder && Z.eqb ev_client ke_client
  | _ => false
  end.
Definition differ_Release (c c' : Node * Event) : bool :=
  negb (Z.eqb (now (fst c)) (now (fst c'))) && negb (Z.eqb (deadline (fst c)) (deadline (fst c'))).
Definition check_Release (entry : (Node * Event) * NodeOut) : bool :=
  let '((s, e), r) := entry in node_out_eqb (Step s e) r.

