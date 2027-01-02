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

Definition core_Message_eqb (a b : Message) : bool :=
  match a, b with | Full a0 a1, Full b0 b1 => Z.eqb a0 b0 && Z.eqb a1 b1 end.
#[global] Instance same_Message : Same core_Message_eqb.
Proof. same_script. Qed.

Ltac unfold_spec := repeat (progress unfold Step, InitNode, Max, Quiet, Send, Nil in *).
Ltac unfold_domains := repeat (progress unfold NodeOK, N, Max, Nil, LocalEventOK, MessageOK, of_message, Assumptions in *).

Local Instance _inst : Constants := mkConstants 2 2.

Definition node_eqb (a b : Node) : bool :=
  Z.eqb (me a) (me b) && Z.eqb (count a) (count b) && Z.eqb (heard a) (heard b).
Definition node_out_eqb (a b : NodeOut) : bool :=
  node_eqb (node a) (node b) && list_eqb core_Message_eqb (out a) (out b).

Definition keys_Tick : list (Z) :=
  flat_map (fun k_count => [k_count]) (zr 0 2).
Definition matches_Tick (k : Z) (c : Node * Event) : bool :=
  let 'k_count := k in
  match snd c with
  | Tick => Z.eqb (count (fst c)) k_count
  | _ => false
  end.
Definition differ_Tick (c c' : Node * Event) : bool :=
  negb (Z.eqb (me (fst c)) (me (fst c'))) && negb (Z.eqb (heard (fst c)) (heard (fst c'))).
Definition check_Tick (entry : (Node * Event) * NodeOut) : bool :=
  let '((s, e), r) := entry in node_out_eqb (Step s e) r.

Definition keys_Tell : list (((Z * Z) * Z)) :=
  flat_map (fun k_me => flat_map (fun k_count => flat_map (fun ke_server => [((k_me, k_count), ke_server)]) (zr 0 1)) (zr 0 2)) (zr 0 1).
Definition matches_Tell (k : ((Z * Z) * Z)) (c : Node * Event) : bool :=
  let '((k_me, k_count), ke_server) := k in
  match snd c with
  | Tell ev_server => Z.eqb (me (fst c)) k_me && Z.eqb (count (fst c)) k_count && Z.eqb ev_server ke_server
  | _ => false
  end.
Definition differ_Tell (c c' : Node * Event) : bool :=
  negb (Z.eqb (heard (fst c)) (heard (fst c'))).
Definition check_Tell (entry : (Node * Event) * NodeOut) : bool :=
  let '((s, e), r) := entry in node_out_eqb (Step s e) r.

Definition keys_EvFull : list (((Z * Z) * Z)) :=
  flat_map (fun k_heard => flat_map (fun ke_to => flat_map (fun ke_from => [((k_heard, ke_to), ke_from)]) (zr 0 1)) (zr 0 1)) ((-1) :: zr 0 1).
Definition matches_EvFull (k : ((Z * Z) * Z)) (c : Node * Event) : bool :=
  let '((k_heard, ke_to), ke_from) := k in
  match snd c with
  | EvFull ev_to ev_from => Z.eqb (heard (fst c)) k_heard && Z.eqb ev_to ke_to && Z.eqb ev_from ke_from
  | _ => false
  end.
Definition differ_EvFull (c c' : Node * Event) : bool :=
  negb (Z.eqb (me (fst c)) (me (fst c'))) && negb (Z.eqb (count (fst c)) (count (fst c'))).
Definition check_EvFull (entry : (Node * Event) * NodeOut) : bool :=
  let '((s, e), r) := entry in node_out_eqb (Step s e) r.

