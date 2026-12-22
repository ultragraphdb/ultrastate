(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
(* The cases of start at config/One.cfg. *)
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
Definition same_state' (a b : StateX) : bool :=
  if every' (fun q0' => Node_eqb ((nodesX a) q0') ((nodesX b) q0')) [0] then (if same_set' Message_eqb (netX a) (netX b) then (same_set' Z.eqb (fullX a) (fullX b)) else false) else false.
Definition init_node_ok' (c : Z * Node) : bool := Node_eqb (InitNode (fst c)) (snd c).
Definition equal_ok' (c : Node * Node * bool) : bool :=
  let '(a, b, e) := c in if Bool.eqb (Node_eqb a b) e then Bool.eqb (Node_eqb b a) e else false.
Definition init_ok' (c : list StateX) : bool := same_set' same_state' [initX] c.
Definition assumed_ok' (c : bool) : bool := Bool.eqb AssumptionsX c.

Definition n0' : Node := (mkNode 0 0 (-1)).
Definition n1' : Node := (mkNode 0 1 (-1)).
Definition n2' : Node := (mkNode 0 2 (-1)).
Definition n3' : Node := (mkNode 0 2 0).
Definition n4' : Node := (mkNode 0 0 0).
Definition n5' : Node := (mkNode 0 1 0).

(* List 1: InitNode of each node *)
Definition init_nodes1' : list (Z * Node) := [
  (0, n0')].

(* List 2: the equality of nodes *)
Definition equal_nodes1' : list (Node * Node * bool) := [
  (n0', n0', true);
  (n0', n1', false);
  (n0', n4', false);
  (n1', n1', true);
  (n1', n2', false);
  (n1', n5', false);
  (n2', n2', true);
  (n2', n0', false);
  (n2', n3', false);
  (n3', n3', true);
  (n3', n5', false);
  (n3', n2', false);
  (n4', n4', true);
  (n4', n3', false);
  (n4', n0', false);
  (n5', n5', true);
  (n5', n3', false);
  (n5', n1', false)].

(* List 3: the initial states *)
Definition initial1' : list (list StateX) := [
  [mkStateX (fun _ : Z => n0') [] []]].

(* List 4: the truth of the assumptions *)
Definition assumed1' : list (bool) := [
  true].

Definition checked' : list (list bool) := [
  map init_node_ok' init_nodes1';
  map equal_ok' equal_nodes1';
  map init_ok' initial1';
  map assumed_ok' assumed1'].

Definition all_cases : bool := every' (every' (fun b : bool => b)) checked'.

Theorem agree : all_cases = true.
Proof.
  first
    [ vm_compute; reflexivity
    | let w := eval vm_compute in (wrong' 1 checked') in
      fail 1 "These cases disagree, each as (list, case):" w ].
Qed.
