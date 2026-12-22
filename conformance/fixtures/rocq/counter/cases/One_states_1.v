(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
(* The cases of states at config/One.cfg, part 1. *)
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
Definition next_ok' (c : StateX * (StateX -> list StateX)) : bool :=
  let (x, f) := c in same_set' same_state' (nextX x) (f x).
Definition truths_ok' (c : StateX * list bool) : bool :=
  let (x, t) := c in seq' Bool.eqb [HeardOfFullX x; FullIsFullX x] t.

Definition n0' : Node := (mkNode 0 0 (-1)).
Definition n1' : Node := (mkNode 0 1 (-1)).
Definition n2' : Node := (mkNode 0 2 (-1)).
Definition n3' : Node := (mkNode 0 2 0).
Definition n4' : Node := (mkNode 0 0 0).
Definition n5' : Node := (mkNode 0 1 0).
Definition x0' : StateX := mkStateX (fun _ : Z => n0') [] [].
Definition x1' : StateX := mkStateX (fun _ : Z => n1') [] [].
Definition x2' : StateX := mkStateX (fun _ : Z => n2') [] [].
Definition x3' : StateX := mkStateX (fun _ : Z => n2') [(Full 0 0)] [0].
Definition x4' : StateX := mkStateX (fun _ : Z => n3') [(Full 0 0)] [0].
Definition x5' : StateX := mkStateX (fun _ : Z => n4') [] [0].
Definition x6' : StateX := mkStateX (fun _ : Z => n5') [] [].
Definition x7' : StateX := mkStateX (fun _ : Z => n0') [(Full 0 0)] [0].
Definition x8' : StateX := mkStateX (fun _ : Z => n0') [(Full 0 0)] [].
Definition x9' : StateX := mkStateX (fun _ : Z => n5') [] [0].
Definition x10' : StateX := mkStateX (fun _ : Z => n4') [] [].
Definition x11' : StateX := mkStateX (fun _ : Z => n1') [(Full 0 0)] [0].
Definition x12' : StateX := mkStateX (fun _ : Z => n3') [] [].
Definition x13' : StateX := mkStateX (fun _ : Z => n4') [(Full 0 0)] [0].
Definition x14' : StateX := mkStateX (fun _ : Z => n5') [(Full 0 0)] [].
Definition x15' : StateX := mkStateX (fun _ : Z => n0') [] [0].
Definition x16' : StateX := mkStateX (fun _ : Z => n3') [(Full 0 0)] [].
Definition x17' : StateX := mkStateX (fun _ : Z => n5') [(Full 0 0)] [0].
Definition x18' : StateX := mkStateX (fun _ : Z => n4') [(Full 0 0)] [].
Definition x19' : StateX := mkStateX (fun _ : Z => n1') [] [0].
Definition x20' : StateX := mkStateX (fun _ : Z => n3') [] [0].
Definition x21' : StateX := mkStateX (fun _ : Z => n2') [] [0].
Definition x22' : StateX := mkStateX (fun _ : Z => n1') [(Full 0 0)] [].
Definition x23' : StateX := mkStateX (fun _ : Z => n2') [(Full 0 0)] [].

(* List 1: the successors of a state under Next *)
Definition next1' : list (StateX * (StateX -> list StateX)) := [
  (x0', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n1') (netX s') (fullX s')]);
  (x1', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s')]);
  (x2', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0])]);
  (x3', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s')]);
  (x4', fun s' : StateX => [
    ]);
  (x5', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s')]);
  (x6', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s')]);
  (x7', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n1') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s')]);
  (x8', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n1') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s')]);
  (x9', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s')]);
  (x10', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s')]);
  (x11', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s')]);
  (x12', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0])]);
  (x13', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s')]);
  (x14', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s')]);
  (x15', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n1') (netX s') (fullX s')]);
  (x16', fun s' : StateX => [
    ]);
  (x17', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s')]);
  (x18', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s')]);
  (x19', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s')]);
  (x20', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s')]);
  (x21', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s')]);
  (x22', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s')]);
  (x23', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s')])].

(* List 2: the truth of the properties in a state *)
Definition truths1' : list (StateX * list bool) := [
  (x0', [true; true]);
  (x1', [true; true]);
  (x2', [true; true]);
  (x3', [true; true]);
  (x4', [true; true]);
  (x5', [false; false]);
  (x6', [false; true]);
  (x7', [true; false]);
  (x8', [true; true]);
  (x9', [false; false]);
  (x10', [false; true]);
  (x11', [true; false]);
  (x12', [true; true]);
  (x13', [false; false]);
  (x14', [false; true]);
  (x15', [true; false]);
  (x16', [true; true]);
  (x17', [false; false]);
  (x18', [false; true]);
  (x19', [true; false]);
  (x20', [true; true]);
  (x21', [true; true]);
  (x22', [true; true]);
  (x23', [true; true])].

Definition checked' : list (list bool) := [
  map next_ok' next1';
  map truths_ok' truths1'].

Definition all_cases : bool := every' (every' (fun b : bool => b)) checked'.

Theorem agree : all_cases = true.
Proof.
  first
    [ vm_compute; reflexivity
    | let w := eval vm_compute in (wrong' 1 checked') in
      fail 1 "These cases disagree, each as (list, case):" w ].
Qed.
