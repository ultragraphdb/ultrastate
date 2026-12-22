(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
(* The cases of steps at config/One.cfg, part 1. *)
From Stdlib Require Import ZArith List Bool.
Import ListNotations.
Open Scope Z_scope.

(* A function on integers: its value at the keys of l, and d at any other. *)
Definition at' {A : Type} (l : list (Z * A)) (d : A) (x : Z) : A :=
  match find (fun c => Z.eqb (fst c) x) l with Some c => snd c | None => d end.
(* A set of integers. *)
Definition in' (l : list Z) (x : Z) : bool := existsb (Z.eqb x) l.
(* f with the value v at k. *)
Definition put' {A : Type} (f : Z -> A) (k : Z) (v : A) (x : Z) : A := if Z.eqb x k then v else f x.
Fixpoint every' {A : Type} (f : A -> bool) (l : list A) : bool :=
  match l with [] => true | a :: l => if f a then every' f l else false end.
Fixpoint some' {A : Type} (f : A -> bool) (l : list A) : bool :=
  match l with [] => false | a :: l => if f a then true else some' f l end.
(* Two lists hold the same elements, as eq tells them apart. *)
Definition within' {A : Type} (eq : A -> A -> bool) (k l : list A) : bool :=
  every' (fun a => some' (eq a) l) k.
Definition same_set' {A : Type} (eq : A -> A -> bool) (k l : list A) : bool :=
  if within' eq k l then within' eq l k else false.
Definition pair' {A B : Type} (f : A -> A -> bool) (g : B -> B -> bool) (x y : A * B) : bool :=
  if f (fst x) (fst y) then g (snd x) (snd y) else false.
Fixpoint seq' {A : Type} (f : A -> A -> bool) (x y : list A) : bool :=
  match x, y with
  | [], [] => true
  | a :: x, b :: y => if f a b then seq' f x y else false
  | _, _ => false
  end.
(* The cases that disagree, each as its list and its place in it, from 1. *)
Fixpoint wrong_in' (n : nat) (l : list bool) : list nat :=
  match l with [] => [] | b :: l => if b then wrong_in' (S n) l else n :: wrong_in' (S n) l end.
Fixpoint wrong' (k : nat) (lists : list (list bool)) : list (nat * nat) :=
  match lists with
  | [] => []
  | l :: rest => map (fun n => (k, n)) (wrong_in' 1 l) ++ wrong' (S k) rest
  end.

From UltraState Require Import Ranges Majority Update Finite Cluster.
From Proof Require Import Spec Exec.

#[local] Instance constants' : Constants := mkConstants 1 2.
Definition step_ok' (c : Node * Event * Node * list Message) : bool :=
  let '(s, e, t, o) := c in let r := Step s e in
  if Node_eqb (node r) t then seq' Message_eqb (out r) o else false.

Definition n0' : Node := (mkNode 0 0 (-1)).
Definition n1' : Node := (mkNode 0 1 (-1)).
Definition n2' : Node := (mkNode 0 2 (-1)).
Definition n3' : Node := (mkNode 0 2 0).
Definition n4' : Node := (mkNode 0 0 0).
Definition n5' : Node := (mkNode 0 1 0).

(* List 1: Step on a node and an event *)
Definition steps1' : list (Node * Event * Node * list Message) := [
  (n0', Tick, n1', []);
  (n0', (Tell 0), n0', []);
  (n0', (EvFull 0 0), n4', []);
  (n1', Tick, n2', []);
  (n1', (Tell 0), n1', []);
  (n1', (EvFull 0 0), n5', []);
  (n2', Tick, n2', []);
  (n2', (Tell 0), n2', [(Full 0 0)]);
  (n2', (EvFull 0 0), n3', []);
  (n3', Tick, n3', []);
  (n3', (Tell 0), n3', [(Full 0 0)]);
  (n3', (EvFull 0 0), n3', []);
  (n4', Tick, n5', []);
  (n4', (Tell 0), n4', []);
  (n4', (EvFull 0 0), n4', []);
  (n5', Tick, n3', []);
  (n5', (Tell 0), n5', []);
  (n5', (EvFull 0 0), n5', [])].

Definition checked' : list (list bool) := [
  map step_ok' steps1'].

Definition all_cases : bool := every' (every' (fun b : bool => b)) checked'.

Theorem agree : all_cases = true.
Proof.
  first
    [ vm_compute; reflexivity
    | let w := eval vm_compute in (wrong' 1 checked') in
      fail 1 "These cases disagree, each as (list, case):" w ].
Qed.
