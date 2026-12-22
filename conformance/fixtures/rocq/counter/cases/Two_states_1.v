(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
(* The cases of states at config/Two.cfg, part 1. *)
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

#[local] Instance constants' : Constants := mkConstants 2 1.
Definition same_state' (a b : StateX) : bool :=
  if every' (fun q0' => Node_eqb ((nodesX a) q0') ((nodesX b) q0')) [0; 1] then (if same_set' Message_eqb (netX a) (netX b) then (same_set' Z.eqb (fullX a) (fullX b)) else false) else false.
Definition next_ok' (c : StateX * (StateX -> list StateX)) : bool :=
  let (x, f) := c in same_set' same_state' (nextX x) (f x).
Definition truths_ok' (c : StateX * list bool) : bool :=
  let (x, t) := c in seq' Bool.eqb [HeardOfFullX x; FullIsFullX x] t.

Definition n0' : Node := (mkNode 0 0 (-1)).
Definition n1' : Node := (mkNode 1 0 (-1)).
Definition n2' : Node := (mkNode 0 1 (-1)).
Definition n3' : Node := (mkNode 1 1 (-1)).
Definition n4' : Node := (mkNode 0 0 1).
Definition n5' : Node := (mkNode 0 1 1).
Definition n6' : Node := (mkNode 1 1 0).
Definition n7' : Node := (mkNode 1 1 1).
Definition n8' : Node := (mkNode 0 1 0).
Definition n9' : Node := (mkNode 1 0 0).
Definition n10' : Node := (mkNode 0 0 0).
Definition n11' : Node := (mkNode 1 0 1).
Definition x0' : StateX := mkStateX (at' [(0, n0')] n1') [] [].
Definition x1' : StateX := mkStateX (at' [(0, n0')] n3') [] [].
Definition x2' : StateX := mkStateX (at' [(0, n0')] n3') [(Full 0 1)] [1].
Definition x3' : StateX := mkStateX (at' [(1, n3')] n4') [(Full 0 1)] [1].
Definition x4' : StateX := mkStateX (at' [(1, n3')] n5') [(Full 0 1)] [1].
Definition x5' : StateX := mkStateX (at' [(1, n3')] n5') [(Full 0 0); (Full 0 1)] [0; 1].
Definition x6' : StateX := mkStateX (at' [(0, n2')] n3') [(Full 0 1)] [1].
Definition x7' : StateX := mkStateX (at' [(0, n2')] n3') [(Full 1 0); (Full 0 1)] [0; 1].
Definition x8' : StateX := mkStateX (at' [(0, n2')] n6') [(Full 1 0); (Full 0 1)] [0; 1].
Definition x9' : StateX := mkStateX (at' [(0, n5')] n6') [(Full 1 0); (Full 0 1)] [0; 1].
Definition x10' : StateX := mkStateX (at' [(0, n2')] n3') [] [].
Definition x11' : StateX := mkStateX (at' [(0, n0')] n3') [(Full 0 1); (Full 1 1)] [1].
Definition x12' : StateX := mkStateX (at' [(0, n0')] n7') [(Full 0 1); (Full 1 1)] [1].
Definition x13' : StateX := mkStateX (at' [(0, n2')] n7') [(Full 0 1); (Full 1 1)] [1].
Definition x14' : StateX := mkStateX (at' [(0, n2')] n7') [(Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x15' : StateX := mkStateX (at' [(0, n5')] n7') [(Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x16' : StateX := mkStateX (at' [(1, n1')] n2') [] [].
Definition x17' : StateX := mkStateX (at' [(0, n2')] n6') [(Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x18' : StateX := mkStateX (at' [(0, n5')] n7') [(Full 0 1); (Full 1 1)] [1].
Definition x19' : StateX := mkStateX (at' [(0, n5')] n7') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x20' : StateX := mkStateX (at' [(0, n4')] n7') [(Full 0 1); (Full 1 1)] [1].
Definition x21' : StateX := mkStateX (at' [(0, n2')] n6') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x22' : StateX := mkStateX (at' [(0, n5')] n6') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x23' : StateX := mkStateX (at' [(0, n2')] n7') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x24' : StateX := mkStateX (at' [(1, n7')] n8') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x25' : StateX := mkStateX (at' [(0, n5')] n7') [(Full 0 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x26' : StateX := mkStateX (at' [(1, n6')] n8') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x27' : StateX := mkStateX (at' [(1, n1')] n2') [(Full 0 0)] [0].
Definition x28' : StateX := mkStateX (at' [(1, n1')] n8') [(Full 0 0)] [0].
Definition x29' : StateX := mkStateX (at' [(1, n3')] n8') [(Full 0 0)] [0].
Definition x30' : StateX := mkStateX (at' [(1, n3')] n8') [(Full 0 0); (Full 0 1)] [0; 1].
Definition x31' : StateX := mkStateX (at' [(1, n3')] n5') [(Full 0 0); (Full 1 0); (Full 0 1)] [0; 1].
Definition x32' : StateX := mkStateX (at' [(0, n2')] n7') [(Full 0 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x33' : StateX := mkStateX (at' [(1, n7')] n8') [(Full 0 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x34' : StateX := mkStateX (at' [(1, n3')] n8') [(Full 0 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x35' : StateX := mkStateX (at' [(1, n3')] n5') [(Full 0 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x36' : StateX := mkStateX (at' [(1, n3')] n8') [(Full 0 0); (Full 1 1)] [0; 1].
Definition x37' : StateX := mkStateX (at' [(1, n7')] n8') [(Full 0 0); (Full 1 1)] [0; 1].
Definition x38' : StateX := mkStateX (at' [(1, n7')] n8') [(Full 0 0); (Full 1 0); (Full 1 1)] [0; 1].
Definition x39' : StateX := mkStateX (at' [(1, n1')] n2') [(Full 1 0)] [0].
Definition x40' : StateX := mkStateX (at' [(0, n2')] n9') [(Full 1 0)] [0].
Definition x41' : StateX := mkStateX (at' [(0, n2')] n6') [(Full 1 0)] [0].
Definition x42' : StateX := mkStateX (at' [(0, n2')] n6') [(Full 0 0); (Full 1 0)] [0].
Definition x43' : StateX := mkStateX (at' [(1, n6')] n8') [(Full 0 0); (Full 1 0)] [0].
Definition x44' : StateX := mkStateX (at' [(1, n6')] n8') [(Full 0 0); (Full 1 0); (Full 1 1)] [0; 1].
Definition x45' : StateX := mkStateX (at' [(1, n6')] n8') [(Full 0 0); (Full 1 0); (Full 0 1)] [0; 1].
Definition x46' : StateX := mkStateX (at' [(0, n2')] n6') [(Full 0 0); (Full 1 0); (Full 1 1)] [0; 1].
Definition x47' : StateX := mkStateX (at' [(0, n2')] n6') [(Full 1 0); (Full 1 1)] [0; 1].
Definition x48' : StateX := mkStateX (at' [(0, n2')] n3') [(Full 0 0); (Full 0 1)] [0; 1].
Definition x49' : StateX := mkStateX (at' [(0, n2')] n3') [(Full 0 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x50' : StateX := mkStateX (at' [(0, n2')] n3') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x51' : StateX := mkStateX (at' [(1, n3')] n8') [(Full 0 0); (Full 1 0)] [0].
Definition x52' : StateX := mkStateX (at' [(1, n1')] n8') [(Full 0 0); (Full 1 0)] [0].
Definition x53' : StateX := mkStateX (at' [(0, n8')] n9') [(Full 0 0); (Full 1 0)] [0].
Definition x54' : StateX := mkStateX (at' [(1, n1')] n2') [(Full 0 0); (Full 1 0)] [0].
Definition x55' : StateX := mkStateX (at' [(0, n2')] n3') [(Full 0 0); (Full 1 0)] [0].
Definition x56' : StateX := mkStateX (at' [(0, n2')] n3') [(Full 0 0); (Full 1 0); (Full 1 1)] [0; 1].
Definition x57' : StateX := mkStateX (at' [(0, n2')] n7') [(Full 0 0); (Full 1 0); (Full 1 1)] [0; 1].
Definition x58' : StateX := mkStateX (at' [(1, n3')] n5') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x59' : StateX := mkStateX (at' [(0, n2')] n3') [(Full 0 0)] [0].
Definition x60' : StateX := mkStateX (at' [(1, n3')] n4') [(Full 0 1); (Full 1 1)] [1].
Definition x61' : StateX := mkStateX (at' [(0, n0')] n3') [(Full 1 1)] [1].
Definition x62' : StateX := mkStateX (at' [(0, n0')] n7') [(Full 1 1)] [1].
Definition x63' : StateX := mkStateX (at' [(0, n2')] n7') [(Full 1 1)] [1].
Definition x64' : StateX := mkStateX (at' [(1, n3')] n8') [(Full 0 0); (Full 1 0); (Full 1 1)] [0; 1].
Definition x65' : StateX := mkStateX (at' [(0, n2')] n7') [(Full 1 0); (Full 1 1)] [0; 1].
Definition x66' : StateX := mkStateX (at' [(0, n5')] n6') [(Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x67' : StateX := mkStateX (at' [(0, n2')] n3') [(Full 0 1); (Full 1 1)] [1].
Definition x68' : StateX := mkStateX (at' [(1, n3')] n8') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x69' : StateX := mkStateX (at' [(0, n2')] n6') [(Full 0 0); (Full 1 0); (Full 0 1)] [0; 1].
Definition x70' : StateX := mkStateX (at' [(0, n2')] n3') [(Full 0 0); (Full 1 0); (Full 0 1)] [0; 1].
Definition x71' : StateX := mkStateX (at' [(0, n2')] n3') [(Full 1 0)] [0].
Definition x72' : StateX := mkStateX (at' [(0, n2')] n3') [(Full 1 0); (Full 1 1)] [0; 1].
Definition x73' : StateX := mkStateX (at' [(0, n2')] n3') [(Full 1 1)] [1].
Definition x74' : StateX := mkStateX (at' [(0, n2')] n9') [(Full 0 0); (Full 1 0)] [0].
Definition x75' : StateX := mkStateX (at' [(0, n2')] n7') [(Full 0 0); (Full 1 1)] [0; 1].
Definition x76' : StateX := mkStateX (at' [(1, n3')] n5') [(Full 0 1); (Full 1 1)] [1].
Definition x77' : StateX := mkStateX (at' [(1, n3')] n5') [(Full 1 0); (Full 0 1)] [0; 1].
Definition x78' : StateX := mkStateX (at' [(0, n2')] n3') [(Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x79' : StateX := mkStateX (at' [(1, n3')] n5') [(Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x80' : StateX := mkStateX (at' [(1, n3')] n8') [(Full 0 0); (Full 1 0); (Full 0 1)] [0; 1].
Definition x81' : StateX := mkStateX (at' [(0, n5')] n6') [(Full 0 0); (Full 1 0); (Full 0 1)] [0; 1].
Definition x82' : StateX := mkStateX (at' [(0, n2')] n3') [(Full 0 0); (Full 1 1)] [0; 1].
Definition x83' : StateX := mkStateX (at' [(0, n10')] n9') [(Full 1 0); (Full 1 1)] [0; 1].
Definition x84' : StateX := mkStateX (at' [(1, n0')] n5') [(Full 1 0); (Full 1 1)] [].
Definition x85' : StateX := mkStateX (at' [(0, n0')] n5') [(Full 1 0)] [0; 1].
Definition x86' : StateX := mkStateX (at' [(1, n3')] n8') [(Full 0 1)] [1].
Definition x87' : StateX := mkStateX (at' [(0, n0')] n4') [] [0].
Definition x88' : StateX := mkStateX (at' [(0, n10')] n5') [] [].
Definition x89' : StateX := mkStateX (at' [(1, n1')] n8') [(Full 0 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x90' : StateX := mkStateX (at' [(0, n2')] n8') [(Full 1 0)] [0].
Definition x91' : StateX := mkStateX (at' [(1, n11')] n5') [(Full 0 1); (Full 1 1)] [1].
Definition x92' : StateX := mkStateX (at' [(1, n1')] n7') [(Full 0 1); (Full 1 1)] [].
Definition x93' : StateX := mkStateX (at' [(0, n8')] n9') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x94' : StateX := mkStateX (at' [(0, n6')] n7') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x95' : StateX := mkStateX (at' [(0, n10')] n3') [(Full 0 1); (Full 1 1)] [0; 1].
Definition x96' : StateX := mkStateX (at' [(1, n4')] n8') [(Full 0 0)] [0].
Definition x97' : StateX := mkStateX (at' [(1, n1')] n8') [] [0; 1].
Definition x98' : StateX := mkStateX (fun _ : Z => n0') [] [].
Definition x99' : StateX := mkStateX (at' [(1, n11')] n6') [(Full 0 1)] [0; 1].
Definition x100' : StateX := mkStateX (at' [(1, n1')] n5') [(Full 0 0)] [].
Definition x101' : StateX := mkStateX (at' [(0, n1')] n7') [] [0; 1].
Definition x102' : StateX := mkStateX (at' [(1, n1')] n2') [(Full 1 0); (Full 1 1)] [0].
Definition x103' : StateX := mkStateX (at' [(1, n0')] n4') [(Full 0 1)] [0].
Definition x104' : StateX := mkStateX (at' [(0, n1')] n6') [(Full 1 0)] [].
Definition x105' : StateX := mkStateX (at' [(0, n0')] n2') [(Full 1 0); (Full 0 1)] [0].
Definition x106' : StateX := mkStateX (at' [(0, n5')] n6') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [1].
Definition x107' : StateX := mkStateX (at' [(0, n0')] n11') [(Full 1 1)] [1].
Definition x108' : StateX := mkStateX (at' [(1, n0')] n5') [(Full 1 1)] [0].
Definition x109' : StateX := mkStateX (at' [(1, n1')] n2') [(Full 1 0); (Full 1 1)] [1].
Definition x110' : StateX := mkStateX (at' [(1, n2')] n5') [(Full 1 1)] [0].
Definition x111' : StateX := mkStateX (at' [(1, n11')] n8') [(Full 0 0)] [1].
Definition x112' : StateX := mkStateX (at' [(1, n1')] n11') [(Full 1 0)] [].
Definition x113' : StateX := mkStateX (at' [(0, n0')] n7') [(Full 1 1)] [0; 1].
Definition x114' : StateX := mkStateX (at' [(0, n4')] n5') [] [1].
Definition x115' : StateX := mkStateX (at' [(0, n1')] n6') [(Full 1 0)] [0].
Definition x116' : StateX := mkStateX (at' [(1, n1')] n10') [(Full 0 0); (Full 1 0)] [].
Definition x117' : StateX := mkStateX (at' [(0, n1')] n7') [(Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x118' : StateX := mkStateX (fun _ : Z => n2') [(Full 1 0); (Full 0 1); (Full 1 1)] [1].
Definition x119' : StateX := mkStateX (at' [(0, n0')] n11') [(Full 0 1); (Full 1 1)] [1].
Definition x120' : StateX := mkStateX (at' [(1, n11')] n6') [] [0].
Definition x121' : StateX := mkStateX (at' [(0, n0')] n1') [(Full 0 0); (Full 1 0)] [0].
Definition x122' : StateX := mkStateX (at' [(1, n2')] n7') [(Full 0 1)] [0; 1].
Definition x123' : StateX := mkStateX (at' [(0, n10')] n3') [(Full 0 0)] [0].
Definition x124' : StateX := mkStateX (fun _ : Z => n11') [(Full 1 1)] [].
Definition x125' : StateX := mkStateX (at' [(0, n0')] n7') [(Full 0 0); (Full 1 1)] [0].
Definition x126' : StateX := mkStateX (at' [(0, n2')] n6') [(Full 0 0); (Full 0 1)] [0; 1].
Definition x127' : StateX := mkStateX (at' [(1, n1')] n11') [(Full 0 0)] [0; 1].
Definition x128' : StateX := mkStateX (at' [(1, n11')] n2') [(Full 0 0); (Full 1 1)] [0].
Definition x129' : StateX := mkStateX (at' [(0, n0')] n7') [(Full 0 0)] [0].
Definition x130' : StateX := mkStateX (at' [(0, n0')] n3') [(Full 1 0); (Full 0 1); (Full 1 1)] [].
Definition x131' : StateX := mkStateX (at' [(1, n1')] n11') [(Full 0 1)] [1].
Definition x132' : StateX := mkStateX (at' [(1, n11')] n2') [(Full 1 0); (Full 1 1)] [].
Definition x133' : StateX := mkStateX (at' [(1, n3')] n4') [(Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x134' : StateX := mkStateX (at' [(0, n3')] n7') [(Full 0 0); (Full 1 0); (Full 1 1)] [0; 1].
Definition x135' : StateX := mkStateX (at' [(0, n10')] n6') [(Full 0 0); (Full 1 0); (Full 1 1)] [0; 1].
Definition x136' : StateX := mkStateX (at' [(1, n1')] n4') [(Full 0 0)] [].
Definition x137' : StateX := mkStateX (at' [(0, n2')] n9') [(Full 0 1)] [1].
Definition x138' : StateX := mkStateX (fun _ : Z => n8') [(Full 0 0); (Full 1 0)] [].
Definition x139' : StateX := mkStateX (at' [(1, n11')] n8') [(Full 0 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x140' : StateX := mkStateX (at' [(0, n10')] n7') [(Full 0 1); (Full 1 1)] [1].
Definition x141' : StateX := mkStateX (at' [(1, n1')] n6') [(Full 1 0); (Full 1 1)] [0; 1].
Definition x142' : StateX := mkStateX (at' [(0, n2')] n5') [(Full 0 0); (Full 0 1); (Full 1 1)] [0].
Definition x143' : StateX := mkStateX (at' [(1, n1')] n11') [(Full 0 1); (Full 1 1)] [0; 1].
Definition x144' : StateX := mkStateX (at' [(0, n0')] n11') [(Full 1 0)] [].
Definition x145' : StateX := mkStateX (at' [(0, n0')] n2') [(Full 1 1)] [0; 1].
Definition x146' : StateX := mkStateX (fun _ : Z => n3') [(Full 1 0); (Full 0 1); (Full 1 1)] [].
Definition x147' : StateX := mkStateX (at' [(1, n10')] n9') [(Full 0 0)] [0; 1].
Definition x148' : StateX := mkStateX (at' [(1, n11')] n4') [(Full 1 1)] [].
Definition x149' : StateX := mkStateX (at' [(0, n0')] n2') [(Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x150' : StateX := mkStateX (at' [(0, n2')] n3') [(Full 0 0)] [0; 1].
Definition x151' : StateX := mkStateX (at' [(1, n11')] n2') [(Full 0 1)] [1].
Definition x152' : StateX := mkStateX (at' [(1, n0')] n9') [(Full 0 0)] [].
Definition x153' : StateX := mkStateX (at' [(0, n0')] n3') [(Full 1 0); (Full 0 1)] [0; 1].
Definition x154' : StateX := mkStateX (at' [(1, n2')] n8') [(Full 1 1)] [0].
Definition x155' : StateX := mkStateX (at' [(1, n1')] n5') [] [0; 1].
Definition x156' : StateX := mkStateX (at' [(0, n0')] n6') [(Full 1 1)] [].
Definition x157' : StateX := mkStateX (at' [(0, n4')] n7') [(Full 0 1); (Full 1 1)] [0; 1].
Definition x158' : StateX := mkStateX (at' [(0, n6')] n8') [] [0; 1].
Definition x159' : StateX := mkStateX (at' [(0, n10')] n3') [(Full 0 0); (Full 1 0)] [0; 1].
Definition x160' : StateX := mkStateX (at' [(0, n10')] n3') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [1].
Definition x161' : StateX := mkStateX (at' [(0, n8')] n9') [(Full 0 0); (Full 0 1); (Full 1 1)] [1].
Definition x162' : StateX := mkStateX (at' [(0, n8')] n9') [(Full 1 0); (Full 1 1)] [0].
Definition x163' : StateX := mkStateX (at' [(0, n1')] n11') [] [1].
Definition x164' : StateX := mkStateX (at' [(0, n10')] n3') [(Full 0 1); (Full 1 1)] [1].
Definition x165' : StateX := mkStateX (at' [(0, n0')] n3') [(Full 0 1); (Full 1 1)] [0; 1].
Definition x166' : StateX := mkStateX (at' [(1, n2')] n8') [(Full 1 0); (Full 0 1)] [0; 1].
Definition x167' : StateX := mkStateX (at' [(1, n1')] n11') [] [0; 1].
Definition x168' : StateX := mkStateX (at' [(0, n0')] n6') [(Full 0 0); (Full 0 1)] [].
Definition x169' : StateX := mkStateX (at' [(0, n8')] n9') [(Full 0 0); (Full 1 0); (Full 1 1)] [0; 1].
Definition x170' : StateX := mkStateX (at' [(0, n1')] n3') [] [].
Definition x171' : StateX := mkStateX (at' [(1, n11')] n8') [(Full 1 0)] [0; 1].
Definition x172' : StateX := mkStateX (at' [(1, n11')] n2') [(Full 0 0); (Full 1 0); (Full 0 1)] [0].
Definition x173' : StateX := mkStateX (at' [(0, n6')] n9') [(Full 0 0); (Full 1 0); (Full 1 1)] [0; 1].
Definition x174' : StateX := mkStateX (at' [(0, n5')] n7') [] [1].
Definition x175' : StateX := mkStateX (at' [(1, n11')] n2') [(Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x176' : StateX := mkStateX (at' [(1, n0')] n11') [(Full 0 1)] [].
Definition x177' : StateX := mkStateX (at' [(1, n10')] n3') [(Full 0 1); (Full 1 1)] [0; 1].
Definition x178' : StateX := mkStateX (at' [(0, n5')] n6') [(Full 0 1)] [0; 1].
Definition x179' : StateX := mkStateX (at' [(0, n0')] n4') [(Full 0 0); (Full 1 0)] [1].
Definition x180' : StateX := mkStateX (at' [(1, n0')] n4') [] [].
Definition x181' : StateX := mkStateX (at' [(1, n0')] n2') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [1].
Definition x182' : StateX := mkStateX (fun _ : Z => n5') [(Full 0 0); (Full 0 1)] [1].
Definition x183' : StateX := mkStateX (at' [(1, n1')] n4') [] [0; 1].
Definition x184' : StateX := mkStateX (at' [(1, n0')] n5') [(Full 1 0); (Full 0 1)] [].
Definition x185' : StateX := mkStateX (at' [(0, n1')] n7') [(Full 1 0); (Full 1 1)] [0; 1].
Definition x186' : StateX := mkStateX (at' [(1, n3')] n5') [(Full 0 1); (Full 1 1)] [].
Definition x187' : StateX := mkStateX (at' [(0, n5')] n9') [] [0; 1].
Definition x188' : StateX := mkStateX (at' [(0, n4')] n6') [(Full 0 1); (Full 1 1)] [1].
Definition x189' : StateX := mkStateX (at' [(0, n6')] n9') [(Full 0 0); (Full 0 1); (Full 1 1)] [1].
Definition x190' : StateX := mkStateX (at' [(0, n3')] n6') [(Full 0 0); (Full 1 0)] [0].
Definition x191' : StateX := mkStateX (at' [(1, n4')] n5') [(Full 0 0); (Full 1 0); (Full 1 1)] [0; 1].
Definition x192' : StateX := mkStateX (at' [(1, n0')] n5') [] [0].
Definition x193' : StateX := mkStateX (at' [(1, n1')] n3') [(Full 1 1)] [1].
Definition x194' : StateX := mkStateX (at' [(1, n2')] n5') [(Full 1 0); (Full 1 1)] [0; 1].
Definition x195' : StateX := mkStateX (at' [(0, n2')] n4') [(Full 0 0); (Full 1 0)] [1].
Definition x196' : StateX := mkStateX (at' [(0, n0')] n6') [(Full 1 0); (Full 1 1)] [1].
Definition x197' : StateX := mkStateX (fun _ : Z => n1') [(Full 1 1)] [0; 1].
Definition x198' : StateX := mkStateX (at' [(1, n6')] n8') [(Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x199' : StateX := mkStateX (at' [(0, n0')] n11') [(Full 0 0); (Full 1 1)] [0; 1].
Definition x200' : StateX := mkStateX (at' [(0, n1')] n11') [] [].
Definition x201' : StateX := mkStateX (at' [(1, n1')] n6') [(Full 0 0); (Full 0 1)] [1].
Definition x202' : StateX := mkStateX (at' [(1, n2')] n8') [(Full 0 0); (Full 1 0); (Full 0 1)] [].
Definition x203' : StateX := mkStateX (at' [(0, n4')] n9') [(Full 0 0); (Full 1 0)] [1].
Definition x204' : StateX := mkStateX (at' [(1, n4')] n8') [] [0].
Definition x205' : StateX := mkStateX (at' [(0, n6')] n9') [(Full 0 0); (Full 1 0); (Full 1 1)] [1].
Definition x206' : StateX := mkStateX (at' [(0, n2')] n7') [(Full 1 1)] [].
Definition x207' : StateX := mkStateX (at' [(1, n1')] n5') [(Full 1 0); (Full 0 1)] [0; 1].
Definition x208' : StateX := mkStateX (at' [(1, n0')] n5') [] [].
Definition x209' : StateX := mkStateX (at' [(0, n0')] n3') [(Full 0 1)] [0; 1].
Definition x210' : StateX := mkStateX (fun _ : Z => n5') [(Full 0 0)] [0].
Definition x211' : StateX := mkStateX (at' [(1, n8')] n9') [] [0].
Definition x212' : StateX := mkStateX (at' [(0, n10')] n7') [(Full 1 1)] [1].
Definition x213' : StateX := mkStateX (at' [(0, n0')] n3') [(Full 1 1)] [0; 1].
Definition x214' : StateX := mkStateX (at' [(0, n0')] n5') [(Full 1 1)] [].
Definition x215' : StateX := mkStateX (at' [(1, n10')] n9') [(Full 0 0); (Full 1 0)] [0; 1].
Definition x216' : StateX := mkStateX (at' [(1, n11')] n8') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [].
Definition x217' : StateX := mkStateX (at' [(0, n8')] n9') [(Full 1 0)] [0; 1].
Definition x218' : StateX := mkStateX (at' [(0, n2')] n8') [(Full 1 0); (Full 0 1)] [1].
Definition x219' : StateX := mkStateX (at' [(0, n10')] n9') [(Full 1 0); (Full 0 1)] [1].
Definition x220' : StateX := mkStateX (at' [(0, n10')] n3') [(Full 1 0)] [].
Definition x221' : StateX := mkStateX (at' [(0, n0')] n3') [(Full 0 0); (Full 1 1)] [0; 1].
Definition x222' : StateX := mkStateX (at' [(1, n2')] n8') [(Full 0 1)] [0; 1].
Definition x223' : StateX := mkStateX (fun _ : Z => n9') [(Full 0 0); (Full 1 0)] [0; 1].
Definition x224' : StateX := mkStateX (at' [(0, n10')] n7') [(Full 0 0); (Full 1 0); (Full 1 1)] [1].
Definition x225' : StateX := mkStateX (at' [(0, n4')] n5') [(Full 0 1); (Full 1 1)] [0; 1].
Definition x226' : StateX := mkStateX (at' [(0, n0')] n1') [(Full 1 0)] [].
Definition x227' : StateX := mkStateX (at' [(0, n10')] n3') [(Full 1 0)] [0; 1].
Definition x228' : StateX := mkStateX (at' [(1, n8')] n9') [] [].
Definition x229' : StateX := mkStateX (at' [(0, n0')] n3') [] [0].
Definition x230' : StateX := mkStateX (fun _ : Z => n6') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0].
Definition x231' : StateX := mkStateX (at' [(0, n10')] n9') [(Full 0 0); (Full 1 0); (Full 1 1)] [0; 1].
Definition x232' : StateX := mkStateX (at' [(1, n1')] n5') [(Full 1 0)] [].
Definition x233' : StateX := mkStateX (at' [(1, n1')] n2') [(Full 0 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x234' : StateX := mkStateX (at' [(1, n6')] n8') [(Full 0 0); (Full 1 0); (Full 1 1)] [0].
Definition x235' : StateX := mkStateX (at' [(0, n0')] n6') [] [0].
Definition x236' : StateX := mkStateX (at' [(1, n1')] n7') [(Full 0 0)] [0].
Definition x237' : StateX := mkStateX (at' [(0, n0')] n2') [(Full 1 0)] [0].
Definition x238' : StateX := mkStateX (fun _ : Z => n5') [(Full 0 0)] [1].
Definition x239' : StateX := mkStateX (at' [(1, n11')] n2') [(Full 0 0); (Full 1 1)] [1].
Definition x240' : StateX := mkStateX (at' [(1, n10')] n9') [(Full 0 0)] [].
Definition x241' : StateX := mkStateX (at' [(0, n6')] n9') [(Full 0 0); (Full 1 0)] [0; 1].
Definition x242' : StateX := mkStateX (at' [(0, n3')] n6') [(Full 0 0); (Full 1 0); (Full 0 1)] [].
Definition x243' : StateX := mkStateX (fun _ : Z => n10') [(Full 0 0); (Full 1 0)] [0; 1].
Definition x244' : StateX := mkStateX (at' [(1, n2')] n9') [] [1].
Definition x245' : StateX := mkStateX (at' [(1, n1')] n8') [(Full 0 1)] [1].
Definition x246' : StateX := mkStateX (at' [(1, n2')] n7') [(Full 1 0)] [0; 1].
Definition x247' : StateX := mkStateX (at' [(1, n1')] n5') [(Full 0 0); (Full 1 0)] [1].
Definition x248' : StateX := mkStateX (fun _ : Z => n10') [(Full 0 0); (Full 1 0); (Full 0 1)] [].
Definition x249' : StateX := mkStateX (at' [(0, n0')] n3') [(Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x250' : StateX := mkStateX (at' [(0, n2')] n3') [(Full 1 1)] [].
Definition x251' : StateX := mkStateX (at' [(1, n10')] n11') [(Full 0 0)] [1].
Definition x252' : StateX := mkStateX (at' [(1, n10')] n7') [(Full 1 0)] [].
Definition x253' : StateX := mkStateX (at' [(1, n1')] n8') [(Full 0 1); (Full 1 1)] [1].
Definition x254' : StateX := mkStateX (at' [(1, n7')] n8') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0].
Definition x255' : StateX := mkStateX (at' [(1, n0')] n5') [(Full 0 1); (Full 1 1)] [0; 1].
Definition x256' : StateX := mkStateX (at' [(0, n10')] n9') [(Full 0 0); (Full 1 0); (Full 0 1)] [].
Definition x257' : StateX := mkStateX (at' [(0, n6')] n9') [(Full 1 0)] [0; 1].
Definition x258' : StateX := mkStateX (at' [(0, n5')] n7') [(Full 1 0); (Full 0 1)] [0; 1].
Definition x259' : StateX := mkStateX (at' [(1, n4')] n8') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x260' : StateX := mkStateX (at' [(0, n10')] n9') [(Full 1 0)] [].
Definition x261' : StateX := mkStateX (at' [(0, n0')] n1') [(Full 1 1)] [1].
Definition x262' : StateX := mkStateX (at' [(0, n3')] n7') [(Full 0 1)] [0].
Definition x263' : StateX := mkStateX (at' [(0, n0')] n9') [(Full 0 0); (Full 1 0); (Full 1 1)] [0].
Definition x264' : StateX := mkStateX (at' [(0, n10')] n9') [(Full 1 0); (Full 0 1); (Full 1 1)] [].
Definition x265' : StateX := mkStateX (at' [(1, n2')] n4') [(Full 0 0); (Full 1 1)] [0; 1].
Definition x266' : StateX := mkStateX (at' [(0, n2')] n7') [(Full 1 1)] [0; 1].
Definition x267' : StateX := mkStateX (at' [(1, n11')] n6') [(Full 1 0)] [0; 1].
Definition x268' : StateX := mkStateX (at' [(0, n10')] n7') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [1].
Definition x269' : StateX := mkStateX (at' [(1, n2')] n4') [(Full 0 1); (Full 1 1)] [0; 1].
Definition x270' : StateX := mkStateX (at' [(1, n2')] n8') [(Full 0 0); (Full 1 0); (Full 1 1)] [0; 1].
Definition x271' : StateX := mkStateX (at' [(0, n4')] n6') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0].
Definition x272' : StateX := mkStateX (at' [(0, n0')] n6') [(Full 0 0); (Full 1 1)] [1].
Definition x273' : StateX := mkStateX (at' [(0, n3')] n9') [(Full 0 0)] [0; 1].
Definition x274' : StateX := mkStateX (at' [(1, n1')] n2') [(Full 1 1)] [].
Definition x275' : StateX := mkStateX (at' [(0, n2')] n4') [(Full 0 0); (Full 1 1)] [1].
Definition x276' : StateX := mkStateX (at' [(1, n0')] n5') [(Full 1 0)] [].
Definition x277' : StateX := mkStateX (at' [(1, n10')] n3') [(Full 0 0); (Full 1 0); (Full 1 1)] [0; 1].
Definition x278' : StateX := mkStateX (at' [(0, n2')] n6') [(Full 1 0); (Full 0 1)] [0].
Definition x279' : StateX := mkStateX (at' [(1, n1')] n5') [(Full 1 0); (Full 1 1)] [0; 1].
Definition x280' : StateX := mkStateX (at' [(1, n11')] n2') [] [0].
Definition x281' : StateX := mkStateX (fun _ : Z => n0') [(Full 0 1); (Full 1 1)] [1].
Definition x282' : StateX := mkStateX (at' [(1, n6')] n8') [(Full 0 0); (Full 1 1)] [0].
Definition x283' : StateX := mkStateX (at' [(0, n0')] n10') [(Full 0 0); (Full 1 0); (Full 1 1)] [0].
Definition x284' : StateX := mkStateX (at' [(0, n0')] n6') [(Full 1 1)] [1].
Definition x285' : StateX := mkStateX (at' [(0, n0')] n3') [(Full 0 0); (Full 0 1)] [0; 1].
Definition x286' : StateX := mkStateX (at' [(0, n5')] n6') [(Full 0 1); (Full 1 1)] [].
Definition x287' : StateX := mkStateX (at' [(0, n0')] n6') [(Full 1 0)] [0; 1].
Definition x288' : StateX := mkStateX (at' [(1, n10')] n9') [(Full 1 0)] [].
Definition x289' : StateX := mkStateX (at' [(0, n0')] n7') [(Full 1 0); (Full 1 1)] [0; 1].
Definition x290' : StateX := mkStateX (at' [(0, n5')] n6') [(Full 1 0); (Full 0 1); (Full 1 1)] [1].
Definition x291' : StateX := mkStateX (at' [(1, n1')] n9') [(Full 1 1)] [0; 1].
Definition x292' : StateX := mkStateX (fun _ : Z => n9') [(Full 1 0)] [].
Definition x293' : StateX := mkStateX (at' [(0, n0')] n7') [(Full 0 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x294' : StateX := mkStateX (at' [(1, n3')] n5') [] [].
Definition x295' : StateX := mkStateX (at' [(1, n10')] n4') [(Full 0 0)] [1].
Definition x296' : StateX := mkStateX (at' [(1, n1')] n5') [(Full 0 0); (Full 1 0)] [].
Definition x297' : StateX := mkStateX (at' [(0, n2')] n9') [(Full 1 0); (Full 0 1)] [0; 1].
Definition x298' : StateX := mkStateX (at' [(1, n6')] n8') [(Full 0 1)] [0; 1].
Definition x299' : StateX := mkStateX (at' [(1, n11')] n3') [(Full 0 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x300' : StateX := mkStateX (at' [(0, n4')] n9') [(Full 0 0); (Full 1 0); (Full 0 1)] [].
Definition x301' : StateX := mkStateX (at' [(0, n0')] n3') [(Full 1 1)] [0].
Definition x302' : StateX := mkStateX (at' [(0, n6')] n9') [(Full 0 0); (Full 1 0); (Full 0 1)] [].
Definition x303' : StateX := mkStateX (at' [(0, n1')] n11') [(Full 1 1)] [1].
Definition x304' : StateX := mkStateX (at' [(0, n11')] n6') [(Full 1 1)] [].
Definition x305' : StateX := mkStateX (fun _ : Z => n1') [(Full 1 1)] [1].
Definition x306' : StateX := mkStateX (at' [(0, n1')] n3') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [1].
Definition x307' : StateX := mkStateX (fun _ : Z => n9') [(Full 1 0); (Full 0 1)] [1].
Definition x308' : StateX := mkStateX (at' [(0, n10')] n11') [(Full 0 0); (Full 1 0)] [].
Definition x309' : StateX := mkStateX (at' [(0, n0')] n1') [] [0].
Definition x310' : StateX := mkStateX (at' [(0, n0')] n3') [(Full 0 0); (Full 1 0); (Full 1 1)] [].
Definition x311' : StateX := mkStateX (at' [(1, n11')] n6') [] [1].
Definition x312' : StateX := mkStateX (at' [(1, n11')] n6') [(Full 0 1)] [0].
Definition x313' : StateX := mkStateX (at' [(0, n0')] n3') [(Full 1 0); (Full 1 1)] [0; 1].
Definition x314' : StateX := mkStateX (at' [(1, n6')] n7') [(Full 1 0); (Full 0 1)] [0; 1].
Definition x315' : StateX := mkStateX (fun _ : Z => n10') [] [1].
Definition x316' : StateX := mkStateX (at' [(1, n3')] n9') [(Full 1 0)] [1].
Definition x317' : StateX := mkStateX (at' [(1, n10')] n8') [(Full 1 0)] [0; 1].
Definition x318' : StateX := mkStateX (at' [(0, n5')] n6') [(Full 0 0); (Full 1 1)] [].
Definition x319' : StateX := mkStateX (at' [(0, n7')] n9') [(Full 0 0)] [0; 1].
Definition x320' : StateX := mkStateX (at' [(1, n1')] n5') [(Full 1 1)] [].
Definition x321' : StateX := mkStateX (at' [(0, n2')] n9') [(Full 0 0); (Full 1 0); (Full 0 1)] [0; 1].
Definition x322' : StateX := mkStateX (fun _ : Z => n6') [(Full 0 0); (Full 1 0)] [0].
Definition x323' : StateX := mkStateX (at' [(0, n10')] n3') [(Full 0 0); (Full 1 0); (Full 0 1)] [0].
Definition x324' : StateX := mkStateX (at' [(1, n7')] n9') [] [1].
Definition x325' : StateX := mkStateX (at' [(1, n3')] n4') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x326' : StateX := mkStateX (at' [(1, n7')] n8') [(Full 0 1)] [0; 1].
Definition x327' : StateX := mkStateX (at' [(0, n10')] n9') [] [0; 1].
Definition x328' : StateX := mkStateX (at' [(1, n1')] n7') [(Full 0 1)] [0].
Definition x329' : StateX := mkStateX (at' [(0, n1')] n3') [(Full 0 1); (Full 1 1)] [0; 1].
Definition x330' : StateX := mkStateX (at' [(1, n3')] n5') [(Full 0 0); (Full 1 0)] [0; 1].
Definition x331' : StateX := mkStateX (at' [(0, n10')] n9') [(Full 0 0); (Full 1 0); (Full 1 1)] [1].
Definition x332' : StateX := mkStateX (fun _ : Z => n9') [] [].
Definition x333' : StateX := mkStateX (at' [(1, n10')] n3') [(Full 0 0); (Full 1 0)] [0; 1].
Definition x334' : StateX := mkStateX (at' [(0, n5')] n6') [(Full 0 0); (Full 1 0); (Full 0 1)] [0].
Definition x335' : StateX := mkStateX (at' [(1, n1')] n10') [(Full 0 0)] [1].
Definition x336' : StateX := mkStateX (at' [(0, n0')] n8') [] [].
Definition x337' : StateX := mkStateX (at' [(1, n1')] n2') [(Full 0 1); (Full 1 1)] [1].
Definition x338' : StateX := mkStateX (at' [(0, n3')] n7') [(Full 1 0); (Full 1 1)] [1].
Definition x339' : StateX := mkStateX (at' [(1, n7')] n9') [(Full 0 1)] [0; 1].
Definition x340' : StateX := mkStateX (at' [(1, n1')] n5') [(Full 0 0); (Full 0 1); (Full 1 1)] [0].
Definition x341' : StateX := mkStateX (at' [(1, n0')] n8') [(Full 1 1)] [0; 1].
Definition x342' : StateX := mkStateX (at' [(1, n6')] n8') [(Full 1 1)] [1].
Definition x343' : StateX := mkStateX (at' [(0, n2')] n4') [(Full 0 0)] [1].
Definition x344' : StateX := mkStateX (at' [(1, n0')] n5') [(Full 0 0)] [].
Definition x345' : StateX := mkStateX (at' [(1, n1')] n6') [(Full 0 0); (Full 1 0); (Full 1 1)] [1].
Definition x346' : StateX := mkStateX (at' [(1, n0')] n8') [(Full 0 0); (Full 1 0); (Full 0 1)] [0].
Definition x347' : StateX := mkStateX (at' [(0, n0')] n6') [(Full 0 0); (Full 1 0); (Full 1 1)] [0; 1].
Definition x348' : StateX := mkStateX (at' [(1, n11')] n2') [(Full 1 1)] [0].
Definition x349' : StateX := mkStateX (at' [(0, n0')] n3') [] [0; 1].
Definition x350' : StateX := mkStateX (at' [(0, n2')] n6') [(Full 0 1)] [].
Definition x351' : StateX := mkStateX (at' [(1, n1')] n4') [(Full 1 0)] [1].
Definition x352' : StateX := mkStateX (at' [(1, n1')] n5') [(Full 0 1)] [0].
Definition x353' : StateX := mkStateX (fun _ : Z => n0') [] [1].
Definition x354' : StateX := mkStateX (at' [(1, n7')] n8') [(Full 0 0); (Full 1 0); (Full 1 1)] [1].
Definition x355' : StateX := mkStateX (at' [(1, n1')] n4') [(Full 0 1)] [0].
Definition x356' : StateX := mkStateX (at' [(0, n1')] n8') [] [1].
Definition x357' : StateX := mkStateX (at' [(0, n0')] n5') [] [0].
Definition x358' : StateX := mkStateX (at' [(1, n10')] n8') [(Full 1 0)] [0].
Definition x359' : StateX := mkStateX (at' [(1, n11')] n2') [(Full 0 0); (Full 0 1)] [0; 1].
Definition x360' : StateX := mkStateX (at' [(0, n0')] n11') [(Full 0 0)] [].
Definition x361' : StateX := mkStateX (at' [(1, n1')] n3') [(Full 0 0)] [0; 1].
Definition x362' : StateX := mkStateX (at' [(0, n11')] n7') [(Full 0 1); (Full 1 1)] [1].
Definition x363' : StateX := mkStateX (at' [(1, n4')] n9') [(Full 0 0)] [0; 1].
Definition x364' : StateX := mkStateX (at' [(1, n11')] n4') [(Full 0 0); (Full 1 0)] [].
Definition x365' : StateX := mkStateX (at' [(0, n0')] n1') [(Full 0 0)] [1].
Definition x366' : StateX := mkStateX (at' [(0, n0')] n5') [(Full 1 1)] [1].
Definition x367' : StateX := mkStateX (at' [(0, n4')] n9') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x368' : StateX := mkStateX (at' [(0, n1')] n9') [(Full 0 0); (Full 1 0); (Full 0 1)] [].
Definition x369' : StateX := mkStateX (at' [(1, n1')] n8') [(Full 0 0)] [0; 1].
Definition x370' : StateX := mkStateX (at' [(0, n2')] n6') [] [0; 1].
Definition x371' : StateX := mkStateX (at' [(1, n1')] n11') [(Full 0 1); (Full 1 1)] [1].
Definition x372' : StateX := mkStateX (at' [(0, n5')] n9') [(Full 0 0); (Full 1 0)] [].
Definition x373' : StateX := mkStateX (at' [(1, n1')] n8') [(Full 0 1)] [0; 1].
Definition x374' : StateX := mkStateX (at' [(1, n3')] n8') [(Full 0 0); (Full 0 1); (Full 1 1)] [1].
Definition x375' : StateX := mkStateX (fun _ : Z => n9') [(Full 1 0)] [1].
Definition x376' : StateX := mkStateX (at' [(0, n0')] n6') [] [].
Definition x377' : StateX := mkStateX (at' [(1, n1')] n3') [(Full 0 0); (Full 1 0)] [1].
Definition x378' : StateX := mkStateX (at' [(0, n0')] n5') [] [1].
Definition x379' : StateX := mkStateX (at' [(0, n2')] n4') [(Full 0 1); (Full 1 1)] [1].
Definition x380' : StateX := mkStateX (at' [(1, n1')] n10') [(Full 0 1); (Full 1 1)] [].
Definition x381' : StateX := mkStateX (at' [(0, n1')] n3') [] [0; 1].
Definition x382' : StateX := mkStateX (at' [(0, n2')] n6') [(Full 1 0); (Full 0 1); (Full 1 1)] [0].
Definition x383' : StateX := mkStateX (at' [(0, n10')] n3') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0].
Definition x384' : StateX := mkStateX (at' [(0, n10')] n7') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [].
Definition x385' : StateX := mkStateX (at' [(0, n8')] n9') [(Full 0 0); (Full 1 0); (Full 0 1)] [0; 1].
Definition x386' : StateX := mkStateX (fun _ : Z => n5') [(Full 0 0); (Full 1 1)] [1].
Definition x387' : StateX := mkStateX (at' [(1, n1')] n5') [(Full 0 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x388' : StateX := mkStateX (at' [(0, n10')] n2') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [].
Definition x389' : StateX := mkStateX (at' [(0, n3')] n9') [(Full 0 0); (Full 1 0)] [0; 1].
Definition x390' : StateX := mkStateX (at' [(0, n11')] n3') [(Full 0 0)] [1].
Definition x391' : StateX := mkStateX (at' [(0, n4')] n9') [(Full 0 0); (Full 1 0)] [0; 1].
Definition x392' : StateX := mkStateX (at' [(0, n4')] n6') [(Full 1 1)] [].
Definition x393' : StateX := mkStateX (at' [(1, n1')] n2') [(Full 0 0); (Full 1 0)] [0; 1].
Definition x394' : StateX := mkStateX (at' [(0, n5')] n8') [(Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x395' : StateX := mkStateX (at' [(1, n0')] n9') [(Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x396' : StateX := mkStateX (at' [(1, n1')] n5') [(Full 0 0)] [0].
Definition x397' : StateX := mkStateX (at' [(0, n4')] n5') [(Full 0 0); (Full 1 1)] [0].
Definition x398' : StateX := mkStateX (at' [(1, n1')] n6') [(Full 0 0); (Full 1 0)] [].
Definition x399' : StateX := mkStateX (at' [(1, n11')] n8') [(Full 1 0); (Full 0 1); (Full 1 1)] [1].
Definition x400' : StateX := mkStateX (at' [(0, n2')] n4') [] [].
Definition x401' : StateX := mkStateX (at' [(0, n0')] n3') [(Full 0 0)] [0].
Definition x402' : StateX := mkStateX (fun _ : Z => n2') [(Full 0 0); (Full 1 0); (Full 1 1)] [0; 1].
Definition x403' : StateX := mkStateX (at' [(0, n0')] n8') [(Full 0 0); (Full 1 0); (Full 0 1)] [0; 1].
Definition x404' : StateX := mkStateX (at' [(1, n1')] n5') [(Full 0 1)] [].
Definition x405' : StateX := mkStateX (at' [(0, n0')] n1') [(Full 0 0)] [0].
Definition x406' : StateX := mkStateX (at' [(1, n7')] n8') [(Full 0 0); (Full 1 0); (Full 1 1)] [].
Definition x407' : StateX := mkStateX (at' [(0, n0')] n9') [(Full 1 1)] [1].
Definition x408' : StateX := mkStateX (at' [(0, n2')] n4') [(Full 0 0); (Full 1 0)] [].
Definition x409' : StateX := mkStateX (at' [(0, n0')] n3') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0].
Definition x410' : StateX := mkStateX (at' [(1, n6')] n8') [(Full 0 0)] [].
Definition x411' : StateX := mkStateX (at' [(1, n3')] n9') [(Full 1 0)] [0; 1].
Definition x412' : StateX := mkStateX (at' [(0, n10')] n7') [(Full 0 0); (Full 1 0)] [1].
Definition x413' : StateX := mkStateX (at' [(1, n1')] n2') [(Full 0 1)] [1].
Definition x414' : StateX := mkStateX (at' [(1, n1')] n3') [(Full 0 0); (Full 1 0)] [0].
Definition x415' : StateX := mkStateX (at' [(0, n5')] n9') [] [1].
Definition x416' : StateX := mkStateX (at' [(1, n11')] n9') [(Full 0 0)] [].
Definition x417' : StateX := mkStateX (at' [(0, n0')] n2') [(Full 1 0); (Full 0 1)] [0; 1].
Definition x418' : StateX := mkStateX (at' [(0, n2')] n7') [(Full 0 0); (Full 1 0); (Full 1 1)] [].
Definition x419' : StateX := mkStateX (at' [(0, n10')] n2') [(Full 0 0); (Full 1 0)] [0; 1].
Definition x420' : StateX := mkStateX (at' [(1, n1')] n11') [(Full 0 1)] [].
Definition x421' : StateX := mkStateX (at' [(0, n4')] n7') [(Full 0 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x422' : StateX := mkStateX (at' [(1, n1')] n3') [(Full 0 0)] [0].
Definition x423' : StateX := mkStateX (at' [(1, n11')] n6') [(Full 0 0); (Full 0 1); (Full 1 1)] [1].
Definition x424' : StateX := mkStateX (at' [(0, n1')] n6') [] [1].
Definition x425' : StateX := mkStateX (at' [(1, n3')] n4') [(Full 1 0); (Full 0 1)] [0; 1].
Definition x426' : StateX := mkStateX (at' [(0, n4')] n5') [(Full 0 0); (Full 0 1)] [1].
Definition x427' : StateX := mkStateX (at' [(1, n0')] n11') [(Full 0 1)] [0].
Definition x428' : StateX := mkStateX (at' [(1, n11')] n4') [(Full 0 1); (Full 1 1)] [].
Definition x429' : StateX := mkStateX (at' [(1, n1')] n2') [(Full 1 1)] [1].
Definition x430' : StateX := mkStateX (at' [(0, n2')] n8') [(Full 0 0); (Full 0 1); (Full 1 1)] [0].
Definition x431' : StateX := mkStateX (at' [(0, n0')] n4') [(Full 0 1)] [1].
Definition x432' : StateX := mkStateX (fun _ : Z => n9') [(Full 1 0); (Full 0 1)] [].
Definition x433' : StateX := mkStateX (at' [(0, n0')] n5') [(Full 0 0); (Full 1 1)] [0].
Definition x434' : StateX := mkStateX (at' [(1, n2')] n8') [(Full 0 0)] [].
Definition x435' : StateX := mkStateX (at' [(1, n1')] n4') [(Full 0 1); (Full 1 1)] [0; 1].
Definition x436' : StateX := mkStateX (at' [(0, n0')] n10') [] [].
Definition x437' : StateX := mkStateX (fun _ : Z => n0') [(Full 1 1)] [1].
Definition x438' : StateX := mkStateX (at' [(0, n5')] n7') [(Full 1 0); (Full 0 1); (Full 1 1)] [0].
Definition x439' : StateX := mkStateX (at' [(0, n10')] n9') [(Full 1 0)] [1].
Definition x440' : StateX := mkStateX (at' [(0, n10')] n3') [(Full 1 0); (Full 0 1)] [].
Definition x441' : StateX := mkStateX (at' [(0, n0')] n2') [] [0; 1].
Definition x442' : StateX := mkStateX (at' [(0, n2')] n8') [] [1].
Definition x443' : StateX := mkStateX (at' [(0, n10')] n9') [(Full 0 0); (Full 1 0); (Full 0 1)] [0; 1].
Definition x444' : StateX := mkStateX (at' [(0, n0')] n6') [(Full 0 1)] [1].
Definition x445' : StateX := mkStateX (at' [(0, n8')] n9') [] [1].
Definition x446' : StateX := mkStateX (at' [(0, n0')] n7') [(Full 0 1)] [].
Definition x447' : StateX := mkStateX (at' [(1, n11')] n4') [(Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x448' : StateX := mkStateX (at' [(1, n1')] n5') [(Full 1 0); (Full 1 1)] [0].
Definition x449' : StateX := mkStateX (at' [(1, n3')] n4') [(Full 1 1)] [0; 1].
Definition x450' : StateX := mkStateX (at' [(0, n0')] n7') [(Full 1 0)] [].
Definition x451' : StateX := mkStateX (at' [(0, n0')] n4') [(Full 0 1); (Full 1 1)] [1].
Definition x452' : StateX := mkStateX (at' [(1, n10')] n9') [] [].
Definition x453' : StateX := mkStateX (at' [(0, n0')] n7') [(Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x454' : StateX := mkStateX (fun _ : Z => n3') [(Full 1 0); (Full 1 1)] [0].
Definition x455' : StateX := mkStateX (at' [(0, n2')] n4') [(Full 0 0); (Full 1 1)] [0; 1].
Definition x456' : StateX := mkStateX (at' [(0, n0')] n6') [(Full 1 0); (Full 1 1)] [].
Definition x457' : StateX := mkStateX (at' [(0, n3')] n9') [(Full 0 0); (Full 0 1); (Full 1 1)] [1].
Definition x458' : StateX := mkStateX (at' [(0, n2')] n7') [(Full 1 1)] [0].
Definition x459' : StateX := mkStateX (at' [(1, n1')] n9') [(Full 1 0); (Full 1 1)] [0; 1].
Definition x460' : StateX := mkStateX (at' [(0, n10')] n3') [(Full 0 0); (Full 0 1)] [1].
Definition x461' : StateX := mkStateX (fun _ : Z => n0') [(Full 0 0); (Full 1 0); (Full 0 1)] [0].
Definition x462' : StateX := mkStateX (at' [(0, n2')] n5') [(Full 0 0); (Full 1 0); (Full 1 1)] [].
Definition x463' : StateX := mkStateX (at' [(1, n11')] n2') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x464' : StateX := mkStateX (at' [(1, n0')] n11') [(Full 0 0)] [].
Definition x465' : StateX := mkStateX (at' [(1, n1')] n2') [(Full 0 0); (Full 0 1); (Full 1 1)] [1].
Definition x466' : StateX := mkStateX (at' [(1, n1')] n2') [(Full 0 0); (Full 1 0)] [].
Definition x467' : StateX := mkStateX (at' [(1, n1')] n7') [(Full 0 0); (Full 1 0); (Full 0 1)] [0; 1].
Definition x468' : StateX := mkStateX (at' [(0, n2')] n4') [(Full 0 0)] [].
Definition x469' : StateX := mkStateX (at' [(0, n4')] n7') [] [0; 1].
Definition x470' : StateX := mkStateX (at' [(1, n0')] n3') [] [0].
Definition x471' : StateX := mkStateX (at' [(1, n0')] n9') [(Full 1 0); (Full 0 1)] [1].
Definition x472' : StateX := mkStateX (at' [(1, n11')] n5') [(Full 0 0); (Full 0 1)] [0].
Definition x473' : StateX := mkStateX (at' [(0, n2')] n9') [(Full 0 0); (Full 1 0)] [0; 1].
Definition x474' : StateX := mkStateX (fun _ : Z => n5') [(Full 1 1)] [1].
Definition x475' : StateX := mkStateX (at' [(0, n10')] n7') [] [0; 1].
Definition x476' : StateX := mkStateX (at' [(1, n0')] n7') [(Full 0 1)] [].
Definition x477' : StateX := mkStateX (at' [(1, n1')] n6') [(Full 0 1)] [1].
Definition x478' : StateX := mkStateX (at' [(0, n7')] n8') [(Full 0 0); (Full 1 0)] [].
Definition x479' : StateX := mkStateX (at' [(1, n11')] n8') [(Full 1 0); (Full 0 1)] [0; 1].
Definition x480' : StateX := mkStateX (at' [(1, n0')] n5') [(Full 0 1)] [].
Definition x481' : StateX := mkStateX (at' [(0, n1')] n7') [(Full 0 0); (Full 1 0)] [0; 1].
Definition x482' : StateX := mkStateX (at' [(1, n3')] n7') [(Full 0 1)] [0; 1].
Definition x483' : StateX := mkStateX (at' [(1, n3')] n9') [(Full 0 1); (Full 1 1)] [0; 1].
Definition x484' : StateX := mkStateX (at' [(0, n10')] n7') [(Full 0 1)] [].
Definition x485' : StateX := mkStateX (at' [(1, n0')] n1') [(Full 1 0); (Full 1 1)] [0; 1].
Definition x486' : StateX := mkStateX (at' [(0, n2')] n7') [(Full 0 1)] [].
Definition x487' : StateX := mkStateX (at' [(1, n1')] n5') [(Full 0 1)] [1].
Definition x488' : StateX := mkStateX (at' [(1, n0')] n5') [(Full 1 0); (Full 1 1)] [0].
Definition x489' : StateX := mkStateX (at' [(0, n3')] n9') [(Full 0 1); (Full 1 1)] [0; 1].
Definition x490' : StateX := mkStateX (at' [(1, n2')] n8') [(Full 0 1); (Full 1 1)] [0; 1].
Definition x491' : StateX := mkStateX (at' [(0, n10')] n7') [(Full 0 0); (Full 1 1)] [0].
Definition x492' : StateX := mkStateX (at' [(0, n10')] n11') [(Full 0 0); (Full 1 0); (Full 0 1)] [].
Definition x493' : StateX := mkStateX (at' [(1, n0')] n8') [(Full 0 0)] [0; 1].
Definition x494' : StateX := mkStateX (at' [(1, n2')] n8') [(Full 0 0); (Full 1 0); (Full 1 1)] [0].
Definition x495' : StateX := mkStateX (at' [(0, n0')] n6') [(Full 1 1)] [0; 1].
Definition x496' : StateX := mkStateX (at' [(0, n5')] n9') [(Full 0 0); (Full 1 0)] [0].
Definition x497' : StateX := mkStateX (at' [(0, n0')] n5') [(Full 0 1)] [0].
Definition x498' : StateX := mkStateX (at' [(0, n2')] n7') [(Full 1 0)] [0; 1].
Definition x499' : StateX := mkStateX (at' [(1, n11')] n5') [(Full 0 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x500' : StateX := mkStateX (at' [(0, n10')] n11') [(Full 0 0)] [].
Definition x501' : StateX := mkStateX (at' [(1, n1')] n2') [(Full 0 0); (Full 0 1)] [1].
Definition x502' : StateX := mkStateX (at' [(0, n5')] n6') [(Full 0 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x503' : StateX := mkStateX (at' [(1, n11')] n5') [(Full 0 0); (Full 0 1); (Full 1 1)] [1].
Definition x504' : StateX := mkStateX (at' [(0, n1')] n6') [] [].
Definition x505' : StateX := mkStateX (at' [(1, n1')] n2') [(Full 0 0)] [1].
Definition x506' : StateX := mkStateX (at' [(0, n8')] n9') [(Full 0 0); (Full 1 0)] [].
Definition x507' : StateX := mkStateX (at' [(1, n11')] n2') [(Full 0 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x508' : StateX := mkStateX (at' [(1, n11')] n2') [(Full 0 0); (Full 1 0); (Full 1 1)] [0].
Definition x509' : StateX := mkStateX (at' [(0, n8')] n9') [(Full 0 0); (Full 1 0)] [1].
Definition x510' : StateX := mkStateX (fun _ : Z => n2') [(Full 0 0); (Full 0 1)] [].
Definition x511' : StateX := mkStateX (at' [(1, n8')] n9') [(Full 0 0); (Full 1 0); (Full 1 1)] [0; 1].
Definition x512' : StateX := mkStateX (at' [(1, n11')] n5') [(Full 0 0); (Full 1 0)] [0].
Definition x513' : StateX := mkStateX (at' [(0, n0')] n7') [(Full 0 0); (Full 1 0); (Full 0 1)] [0].
Definition x514' : StateX := mkStateX (at' [(1, n0')] n6') [(Full 0 0); (Full 1 0)] [0].
Definition x515' : StateX := mkStateX (at' [(0, n2')] n4') [] [1].
Definition x516' : StateX := mkStateX (at' [(0, n0')] n6') [(Full 0 1)] [].
Definition x517' : StateX := mkStateX (at' [(0, n1')] n2') [(Full 0 0); (Full 1 0); (Full 1 1)] [0; 1].
Definition x518' : StateX := mkStateX (at' [(0, n2')] n6') [(Full 1 0); (Full 1 1)] [1].
Definition x519' : StateX := mkStateX (at' [(1, n1')] n7') [(Full 0 0); (Full 1 0); (Full 0 1)] [1].
Definition x520' : StateX := mkStateX (at' [(1, n1')] n5') [(Full 0 0); (Full 0 1)] [].
Definition x521' : StateX := mkStateX (at' [(0, n2')] n9') [] [1].
Definition x522' : StateX := mkStateX (at' [(0, n3')] n6') [(Full 1 0); (Full 0 1); (Full 1 1)] [1].
Definition x523' : StateX := mkStateX (at' [(0, n0')] n6') [(Full 0 0); (Full 1 0); (Full 0 1)] [0].
Definition x524' : StateX := mkStateX (at' [(1, n0')] n11') [] [].
Definition x525' : StateX := mkStateX (at' [(0, n0')] n3') [(Full 1 0)] [0].
Definition x526' : StateX := mkStateX (fun _ : Z => n2') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [1].
Definition x527' : StateX := mkStateX (at' [(0, n10')] n5') [(Full 0 0)] [0].
Definition x528' : StateX := mkStateX (at' [(0, n1')] n11') [(Full 1 0)] [].
Definition x529' : StateX := mkStateX (at' [(1, n0')] n6') [(Full 0 0)] [0; 1].
Definition x530' : StateX := mkStateX (at' [(1, n1')] n2') [(Full 0 0); (Full 1 0); (Full 1 1)] [].
Definition x531' : StateX := mkStateX (at' [(0, n10')] n11') [(Full 0 0); (Full 1 0)] [1].
Definition x532' : StateX := mkStateX (at' [(0, n10')] n7') [(Full 1 0); (Full 0 1); (Full 1 1)] [1].
Definition x533' : StateX := mkStateX (at' [(1, n3')] n4') [(Full 1 0); (Full 0 1)] [0].
Definition x534' : StateX := mkStateX (fun _ : Z => n2') [(Full 1 0); (Full 1 1)] [0; 1].
Definition x535' : StateX := mkStateX (at' [(1, n10')] n9') [] [0; 1].
Definition x536' : StateX := mkStateX (at' [(0, n4')] n6') [(Full 0 1)] [1].
Definition x537' : StateX := mkStateX (at' [(0, n0')] n7') [(Full 0 0); (Full 1 0); (Full 1 1)] [0; 1].
Definition x538' : StateX := mkStateX (at' [(1, n3')] n8') [(Full 0 0); (Full 0 1); (Full 1 1)] [].
Definition x539' : StateX := mkStateX (at' [(0, n1')] n6') [(Full 0 1); (Full 1 1)] [0; 1].
Definition x540' : StateX := mkStateX (at' [(0, n0')] n8') [] [1].
Definition x541' : StateX := mkStateX (at' [(1, n1')] n6') [] [0; 1].
Definition x542' : StateX := mkStateX (fun _ : Z => n3') [(Full 0 0)] [].
Definition x543' : StateX := mkStateX (at' [(0, n1')] n4') [(Full 0 1)] [1].
Definition x544' : StateX := mkStateX (at' [(1, n11')] n2') [(Full 1 0)] [0].
Definition x545' : StateX := mkStateX (at' [(0, n8')] n9') [(Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x546' : StateX := mkStateX (at' [(1, n2')] n8') [(Full 1 0)] [0; 1].
Definition x547' : StateX := mkStateX (at' [(0, n10')] n9') [(Full 1 0)] [0; 1].
Definition x548' : StateX := mkStateX (at' [(1, n1')] n5') [] [].
Definition x549' : StateX := mkStateX (at' [(0, n0')] n3') [(Full 0 0); (Full 1 0); (Full 1 1)] [0; 1].
Definition x550' : StateX := mkStateX (at' [(1, n3')] n6') [(Full 0 0); (Full 1 0)] [0].
Definition x551' : StateX := mkStateX (at' [(1, n11')] n4') [(Full 0 0); (Full 1 0)] [0].
Definition x552' : StateX := mkStateX (at' [(0, n10')] n2') [(Full 1 0)] [1].
Definition x553' : StateX := mkStateX (at' [(1, n2')] n4') [(Full 0 0); (Full 0 1)] [0].
Definition x554' : StateX := mkStateX (at' [(1, n3')] n8') [(Full 0 0); (Full 1 0); (Full 0 1)] [0].
Definition x555' : StateX := mkStateX (at' [(0, n10')] n7') [(Full 0 0)] [0; 1].
Definition x556' : StateX := mkStateX (at' [(1, n4')] n5') [(Full 1 0); (Full 1 1)] [0].
Definition x557' : StateX := mkStateX (fun _ : Z => n1') [(Full 1 0); (Full 1 1)] [0; 1].
Definition x558' : StateX := mkStateX (at' [(0, n2')] n3') [] [0].
Definition x559' : StateX := mkStateX (at' [(1, n1')] n10') [(Full 0 1)] [1].
Definition x560' : StateX := mkStateX (at' [(0, n10')] n3') [(Full 0 1)] [1].
Definition x561' : StateX := mkStateX (at' [(0, n4')] n7') [(Full 1 1)] [0].
Definition x562' : StateX := mkStateX (at' [(1, n6')] n8') [(Full 0 0)] [1].
Definition x563' : StateX := mkStateX (at' [(0, n5')] n9') [(Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x564' : StateX := mkStateX (at' [(1, n1')] n7') [(Full 0 1)] [].
Definition x565' : StateX := mkStateX (at' [(0, n1')] n7') [(Full 0 0); (Full 1 1)] [0].
Definition x566' : StateX := mkStateX (at' [(1, n1')] n8') [] [].
Definition x567' : StateX := mkStateX (at' [(1, n0')] n5') [(Full 1 1)] [0; 1].
Definition x568' : StateX := mkStateX (at' [(0, n0')] n6') [(Full 0 0); (Full 1 0)] [1].
Definition x569' : StateX := mkStateX (at' [(1, n10')] n8') [(Full 0 0); (Full 1 0)] [0; 1].
Definition x570' : StateX := mkStateX (fun _ : Z => n2') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [].
Definition x571' : StateX := mkStateX (at' [(1, n0')] n7') [(Full 0 1)] [1].
Definition x572' : StateX := mkStateX (at' [(1, n11')] n8') [(Full 0 0); (Full 1 0)] [0].
Definition x573' : StateX := mkStateX (at' [(1, n1')] n6') [(Full 0 0); (Full 1 0); (Full 1 1)] [0; 1].
Definition x574' : StateX := mkStateX (fun _ : Z => n5') [(Full 1 0); (Full 0 1)] [0; 1].
Definition x575' : StateX := mkStateX (at' [(1, n10')] n9') [(Full 0 0)] [0].
Definition x576' : StateX := mkStateX (at' [(0, n0')] n6') [(Full 0 1); (Full 1 1)] [].
Definition x577' : StateX := mkStateX (at' [(1, n1')] n8') [(Full 1 0)] [1].
Definition x578' : StateX := mkStateX (at' [(0, n2')] n7') [(Full 1 0)] [0].
Definition x579' : StateX := mkStateX (at' [(1, n1')] n9') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [1].
Definition x580' : StateX := mkStateX (at' [(0, n0')] n6') [(Full 0 1); (Full 1 1)] [1].
Definition x581' : StateX := mkStateX (at' [(1, n1')] n2') [(Full 0 0); (Full 1 0); (Full 0 1)] [1].
Definition x582' : StateX := mkStateX (fun _ : Z => n3') [(Full 0 1); (Full 1 1)] [0; 1].
Definition x583' : StateX := mkStateX (at' [(1, n1')] n5') [(Full 0 1); (Full 1 1)] [0; 1].
Definition x584' : StateX := mkStateX (at' [(0, n4')] n6') [(Full 1 0); (Full 0 1); (Full 1 1)] [1].
Definition x585' : StateX := mkStateX (at' [(1, n3')] n4') [(Full 0 1)] [0; 1].
Definition x586' : StateX := mkStateX (at' [(1, n1')] n3') [(Full 0 0); (Full 1 0)] [].
Definition x587' : StateX := mkStateX (at' [(1, n1')] n5') [(Full 0 0); (Full 0 1)] [0; 1].
Definition x588' : StateX := mkStateX (at' [(0, n0')] n11') [] [].
Definition x589' : StateX := mkStateX (at' [(0, n0')] n1') [(Full 1 0)] [0].
Definition x590' : StateX := mkStateX (at' [(0, n1')] n3') [(Full 1 0); (Full 1 1)] [1].
Definition x591' : StateX := mkStateX (at' [(1, n11')] n7') [(Full 0 0)] [0; 1].
Definition x592' : StateX := mkStateX (at' [(0, n4')] n6') [(Full 1 1)] [1].
Definition x593' : StateX := mkStateX (at' [(0, n11')] n7') [(Full 0 0); (Full 0 1)] [0; 1].
Definition x594' : StateX := mkStateX (at' [(1, n3')] n6') [(Full 1 0); (Full 0 1)] [1].
Definition x595' : StateX := mkStateX (at' [(1, n11')] n8') [(Full 1 1)] [1].
Definition x596' : StateX := mkStateX (at' [(1, n1')] n7') [(Full 0 0); (Full 0 1); (Full 1 1)] [0].
Definition x597' : StateX := mkStateX (at' [(0, n0')] n5') [(Full 1 0); (Full 1 1)] [0; 1].
Definition x598' : StateX := mkStateX (at' [(1, n3')] n6') [] [0; 1].
Definition x599' : StateX := mkStateX (at' [(1, n11')] n2') [(Full 1 0); (Full 1 1)] [0; 1].
Definition x600' : StateX := mkStateX (at' [(1, n1')] n5') [(Full 0 0); (Full 0 1)] [0].
Definition x601' : StateX := mkStateX (at' [(1, n1')] n2') [(Full 0 0); (Full 1 1)] [1].
Definition x602' : StateX := mkStateX (at' [(0, n2')] n5') [(Full 0 0); (Full 1 0)] [0; 1].
Definition x603' : StateX := mkStateX (at' [(0, n10')] n3') [(Full 0 0); (Full 1 0)] [0].
Definition x604' : StateX := mkStateX (at' [(0, n5')] n9') [(Full 0 0); (Full 1 0); (Full 1 1)] [0].
Definition x605' : StateX := mkStateX (at' [(1, n0')] n2') [(Full 1 0)] [1].
Definition x606' : StateX := mkStateX (at' [(0, n5')] n6') [(Full 0 0); (Full 1 0)] [].
Definition x607' : StateX := mkStateX (at' [(1, n11')] n9') [(Full 0 0)] [0].
Definition x608' : StateX := mkStateX (at' [(0, n10')] n3') [(Full 0 0); (Full 1 0); (Full 0 1)] [].
Definition x609' : StateX := mkStateX (at' [(0, n0')] n1') [(Full 0 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x610' : StateX := mkStateX (at' [(0, n5')] n7') [(Full 0 1)] [1].
Definition x611' : StateX := mkStateX (at' [(1, n0')] n5') [(Full 0 1)] [0; 1].
Definition x612' : StateX := mkStateX (at' [(0, n0')] n6') [] [1].
Definition x613' : StateX := mkStateX (at' [(0, n11')] n3') [(Full 0 0); (Full 0 1)] [0; 1].
Definition x614' : StateX := mkStateX (at' [(1, n6')] n8') [(Full 1 1)] [0].
Definition x615' : StateX := mkStateX (at' [(1, n1')] n7') [(Full 1 1)] [1].
Definition x616' : StateX := mkStateX (at' [(0, n10')] n9') [(Full 0 0); (Full 1 0)] [].
Definition x617' : StateX := mkStateX (at' [(0, n2')] n9') [(Full 0 0); (Full 1 0); (Full 1 1)] [0; 1].
Definition x618' : StateX := mkStateX (at' [(1, n6')] n7') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x619' : StateX := mkStateX (at' [(1, n10')] n5') [(Full 0 1)] [1].
Definition x620' : StateX := mkStateX (at' [(0, n10')] n7') [(Full 0 0); (Full 1 0); (Full 1 1)] [].
Definition x621' : StateX := mkStateX (at' [(0, n1')] n2') [] [0].
Definition x622' : StateX := mkStateX (at' [(1, n3')] n5') [(Full 1 0); (Full 0 1); (Full 1 1)] [0].
Definition x623' : StateX := mkStateX (at' [(0, n0')] n9') [(Full 0 1); (Full 1 1)] [1].
Definition x624' : StateX := mkStateX (at' [(0, n10')] n3') [(Full 0 1)] [].
Definition x625' : StateX := mkStateX (at' [(0, n0')] n1') [(Full 1 1)] [0; 1].
Definition x626' : StateX := mkStateX (at' [(0, n5')] n7') [(Full 0 0)] [0].
Definition x627' : StateX := mkStateX (at' [(1, n1')] n5') [(Full 1 1)] [1].
Definition x628' : StateX := mkStateX (at' [(0, n0')] n6') [(Full 0 0); (Full 1 0); (Full 1 1)] [1].
Definition x629' : StateX := mkStateX (at' [(1, n0')] n2') [(Full 0 0); (Full 1 0); (Full 1 1)] [0; 1].
Definition x630' : StateX := mkStateX (at' [(0, n5')] n8') [(Full 0 0); (Full 1 0); (Full 1 1)] [1].
Definition x631' : StateX := mkStateX (at' [(0, n10')] n3') [(Full 0 0); (Full 1 1)] [0; 1].
Definition x632' : StateX := mkStateX (at' [(1, n1')] n7') [] [].
Definition x633' : StateX := mkStateX (at' [(1, n1')] n2') [(Full 0 0); (Full 0 1)] [0; 1].
Definition x634' : StateX := mkStateX (at' [(0, n11')] n3') [(Full 0 0); (Full 0 1)] [1].
Definition x635' : StateX := mkStateX (at' [(0, n0')] n6') [(Full 0 1)] [0].
Definition x636' : StateX := mkStateX (at' [(1, n1')] n4') [(Full 0 1)] [].
Definition x637' : StateX := mkStateX (at' [(0, n0')] n3') [(Full 0 1); (Full 1 1)] [0].
Definition x638' : StateX := mkStateX (at' [(0, n3')] n7') [(Full 0 0); (Full 1 1)] [1].
Definition x639' : StateX := mkStateX (at' [(1, n11')] n2') [(Full 1 0); (Full 0 1)] [0; 1].
Definition x640' : StateX := mkStateX (at' [(1, n3')] n9') [] [].
Definition x641' : StateX := mkStateX (at' [(0, n1')] n3') [(Full 1 0)] [0].
Definition x642' : StateX := mkStateX (fun _ : Z => n8') [(Full 0 0); (Full 1 0); (Full 0 1)] [0].
Definition x643' : StateX := mkStateX (at' [(1, n0')] n5') [(Full 1 0); (Full 1 1)] [0; 1].
Definition x644' : StateX := mkStateX (at' [(1, n1')] n7') [(Full 0 1); (Full 1 1)] [0].
Definition x645' : StateX := mkStateX (at' [(1, n1')] n2') [(Full 0 1)] [0; 1].
Definition x646' : StateX := mkStateX (fun _ : Z => n7') [(Full 0 0); (Full 1 1)] [0; 1].
Definition x647' : StateX := mkStateX (at' [(1, n0')] n9') [(Full 1 0); (Full 1 1)] [0; 1].
Definition x648' : StateX := mkStateX (at' [(1, n11')] n2') [(Full 0 0); (Full 1 1)] [].
Definition x649' : StateX := mkStateX (at' [(0, n1')] n7') [(Full 0 0); (Full 1 0); (Full 1 1)] [0; 1].
Definition x650' : StateX := mkStateX (at' [(0, n5')] n6') [(Full 1 0); (Full 0 1)] [0].
Definition x651' : StateX := mkStateX (at' [(1, n11')] n8') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [1].
Definition x652' : StateX := mkStateX (at' [(1, n11')] n2') [(Full 0 0); (Full 0 1)] [0].
Definition x653' : StateX := mkStateX (at' [(0, n4')] n7') [(Full 0 1)] [0; 1].
Definition x654' : StateX := mkStateX (at' [(1, n6')] n8') [(Full 0 0)] [0; 1].
Definition x655' : StateX := mkStateX (at' [(0, n4')] n9') [(Full 0 0); (Full 1 0); (Full 0 1)] [0; 1].
Definition x656' : StateX := mkStateX (at' [(1, n0')] n5') [(Full 0 0); (Full 1 0); (Full 0 1)] [].
Definition x657' : StateX := mkStateX (at' [(1, n0')] n8') [(Full 1 0)] [0; 1].
Definition x658' : StateX := mkStateX (at' [(0, n6')] n7') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [1].
Definition x659' : StateX := mkStateX (at' [(1, n10')] n9') [(Full 0 0); (Full 0 1)] [1].
Definition x660' : StateX := mkStateX (at' [(1, n1')] n5') [(Full 0 0); (Full 1 1)] [].
Definition x661' : StateX := mkStateX (at' [(0, n0')] n2') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x662' : StateX := mkStateX (at' [(0, n6')] n7') [(Full 0 0); (Full 1 1)] [0; 1].
Definition x663' : StateX := mkStateX (at' [(0, n0')] n6') [(Full 1 0); (Full 0 1)] [0; 1].
Definition x664' : StateX := mkStateX (at' [(0, n0')] n10') [(Full 1 0)] [].
Definition x665' : StateX := mkStateX (at' [(1, n1')] n2') [(Full 1 0)] [0; 1].
Definition x666' : StateX := mkStateX (at' [(1, n0')] n2') [(Full 0 0); (Full 1 0); (Full 0 1)] [].
Definition x667' : StateX := mkStateX (at' [(0, n10')] n3') [(Full 0 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x668' : StateX := mkStateX (at' [(0, n0')] n9') [(Full 0 1)] [].
Definition x669' : StateX := mkStateX (at' [(0, n1')] n2') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0].
Definition x670' : StateX := mkStateX (at' [(0, n0')] n3') [(Full 0 0)] [1].
Definition x671' : StateX := mkStateX (at' [(0, n10')] n7') [(Full 0 1); (Full 1 1)] [0].
Definition x672' : StateX := mkStateX (at' [(0, n10')] n3') [(Full 1 0)] [1].
Definition x673' : StateX := mkStateX (at' [(0, n1')] n2') [(Full 1 0)] [0].
Definition x674' : StateX := mkStateX (at' [(0, n2')] n8') [(Full 0 0); (Full 1 0)] [].
Definition x675' : StateX := mkStateX (at' [(1, n5')] n9') [(Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x676' : StateX := mkStateX (at' [(1, n11')] n2') [(Full 0 1)] [].
Definition x677' : StateX := mkStateX (at' [(0, n1')] n3') [] [0].
Definition x678' : StateX := mkStateX (at' [(1, n6')] n8') [(Full 0 0); (Full 1 0); (Full 0 1)] [0].
Definition x679' : StateX := mkStateX (at' [(1, n1')] n4') [(Full 1 0)] [0].
Definition x680' : StateX := mkStateX (at' [(0, n10')] n9') [(Full 1 0); (Full 0 1)] [].
Definition x681' : StateX := mkStateX (at' [(0, n8')] n9') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [1].
Definition x682' : StateX := mkStateX (at' [(0, n2')] n3') [(Full 0 0); (Full 1 0); (Full 0 1)] [0].
Definition x683' : StateX := mkStateX (at' [(0, n10')] n9') [(Full 0 0); (Full 1 0); (Full 0 1)] [0].
Definition x684' : StateX := mkStateX (at' [(1, n6')] n9') [] [1].
Definition x685' : StateX := mkStateX (at' [(1, n0')] n2') [(Full 0 0)] [0; 1].
Definition x686' : StateX := mkStateX (at' [(0, n5')] n7') [(Full 0 0); (Full 1 0); (Full 0 1)] [0].
Definition x687' : StateX := mkStateX (at' [(0, n1')] n6') [(Full 1 0); (Full 0 1); (Full 1 1)] [0].
Definition x688' : StateX := mkStateX (at' [(1, n3')] n9') [(Full 1 0); (Full 1 1)] [1].
Definition x689' : StateX := mkStateX (at' [(0, n2')] n9') [(Full 0 0)] [0; 1].
Definition x690' : StateX := mkStateX (at' [(0, n3')] n6') [(Full 1 0); (Full 1 1)] [].
Definition x691' : StateX := mkStateX (at' [(1, n1')] n7') [] [1].
Definition x692' : StateX := mkStateX (at' [(0, n0')] n9') [(Full 0 0); (Full 1 0); (Full 0 1)] [].
Definition x693' : StateX := mkStateX (at' [(0, n0')] n5') [(Full 0 0)] [0].
Definition x694' : StateX := mkStateX (at' [(0, n2')] n7') [(Full 0 0)] [1].
Definition x695' : StateX := mkStateX (at' [(1, n11')] n8') [(Full 1 0); (Full 0 1)] [1].
Definition x696' : StateX := mkStateX (at' [(0, n0')] n6') [(Full 0 0); (Full 1 0); (Full 1 1)] [].
Definition x697' : StateX := mkStateX (at' [(0, n1')] n7') [(Full 0 0); (Full 1 0); (Full 0 1)] [0].
Definition x698' : StateX := mkStateX (at' [(1, n5')] n8') [(Full 1 0); (Full 0 1)] [0; 1].
Definition x699' : StateX := mkStateX (at' [(1, n1')] n5') [(Full 0 1); (Full 1 1)] [1].
Definition x700' : StateX := mkStateX (at' [(0, n4')] n6') [(Full 0 0); (Full 1 0); (Full 1 1)] [1].
Definition x701' : StateX := mkStateX (at' [(1, n3')] n4') [(Full 0 0); (Full 1 0); (Full 0 1)] [0].
Definition x702' : StateX := mkStateX (at' [(1, n2')] n8') [] [0].
Definition x703' : StateX := mkStateX (at' [(0, n0')] n6') [(Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x704' : StateX := mkStateX (at' [(1, n0')] n5') [(Full 1 1)] [].
Definition x705' : StateX := mkStateX (at' [(1, n2')] n4') [(Full 1 0); (Full 0 1)] [0; 1].
Definition x706' : StateX := mkStateX (at' [(1, n3')] n8') [(Full 0 0); (Full 1 0); (Full 0 1)] [1].
Definition x707' : StateX := mkStateX (at' [(1, n1')] n10') [(Full 0 0); (Full 1 0)] [0; 1].
Definition x708' : StateX := mkStateX (at' [(1, n10')] n7') [(Full 1 0); (Full 0 1); (Full 1 1)] [0].
Definition x709' : StateX := mkStateX (at' [(0, n0')] n7') [(Full 0 1)] [0; 1].
Definition x710' : StateX := mkStateX (at' [(1, n3')] n6') [(Full 0 0); (Full 1 0); (Full 1 1)] [0; 1].
Definition x711' : StateX := mkStateX (at' [(1, n11')] n2') [(Full 0 1); (Full 1 1)] [1].
Definition x712' : StateX := mkStateX (at' [(1, n11')] n2') [] [].
Definition x713' : StateX := mkStateX (at' [(0, n0')] n7') [(Full 0 0); (Full 1 1)] [0; 1].
Definition x714' : StateX := mkStateX (at' [(1, n1')] n3') [(Full 0 0); (Full 1 0); (Full 1 1)] [].
Definition x715' : StateX := mkStateX (at' [(1, n11')] n7') [(Full 0 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x716' : StateX := mkStateX (at' [(0, n10')] n5') [(Full 0 0); (Full 1 0); (Full 1 1)] [1].
Definition x717' : StateX := mkStateX (at' [(1, n2')] n4') [(Full 0 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x718' : StateX := mkStateX (at' [(0, n8')] n9') [(Full 1 0); (Full 0 1); (Full 1 1)] [0].
Definition x719' : StateX := mkStateX (at' [(0, n10')] n11') [(Full 0 0)] [1].
Definition x720' : StateX := mkStateX (at' [(1, n1')] n5') [(Full 0 0); (Full 1 0)] [0].
Definition x721' : StateX := mkStateX (at' [(0, n2')] n9') [(Full 1 0)] [0; 1].
Definition x722' : StateX := mkStateX (at' [(1, n0')] n8') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0].
Definition x723' : StateX := mkStateX (at' [(0, n10')] n5') [(Full 0 0); (Full 1 1)] [0].
Definition x724' : StateX := mkStateX (at' [(0, n0')] n8') [(Full 0 0); (Full 1 0); (Full 0 1)] [1].
Definition x725' : StateX := mkStateX (at' [(1, n1')] n8') [] [1].
Definition x726' : StateX := mkStateX (at' [(1, n3')] n8') [(Full 1 0); (Full 0 1)] [1].
Definition x727' : StateX := mkStateX (at' [(0, n0')] n11') [] [1].
Definition x728' : StateX := mkStateX (at' [(0, n10')] n9') [] [].
Definition x729' : StateX := mkStateX (at' [(0, n1')] n5') [(Full 1 0)] [0].
Definition x730' : StateX := mkStateX (at' [(0, n3')] n6') [(Full 1 0); (Full 1 1)] [0; 1].
Definition x731' : StateX := mkStateX (at' [(0, n10')] n7') [(Full 0 0); (Full 1 1)] [0; 1].
Definition x732' : StateX := mkStateX (at' [(1, n11')] n2') [(Full 0 0)] [0].
Definition x733' : StateX := mkStateX (at' [(1, n10')] n3') [(Full 0 0); (Full 1 1)] [0; 1].
Definition x734' : StateX := mkStateX (at' [(1, n2')] n8') [(Full 0 0)] [0].
Definition x735' : StateX := mkStateX (at' [(1, n10')] n9') [] [0].
Definition x736' : StateX := mkStateX (at' [(1, n1')] n9') [(Full 0 0); (Full 1 0)] [].
Definition x737' : StateX := mkStateX (at' [(0, n0')] n7') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x738' : StateX := mkStateX (at' [(1, n3')] n8') [(Full 0 0); (Full 1 0); (Full 1 1)] [0].
Definition x739' : StateX := mkStateX (at' [(0, n11')] n8') [(Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x740' : StateX := mkStateX (at' [(0, n10')] n3') [(Full 0 1); (Full 1 1)] [].
Definition x741' : StateX := mkStateX (at' [(0, n4')] n7') [(Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x742' : StateX := mkStateX (fun _ : Z => n3') [(Full 0 0); (Full 1 0); (Full 0 1)] [0; 1].
Definition x743' : StateX := mkStateX (at' [(1, n1')] n10') [(Full 0 0); (Full 0 1)] [0; 1].
Definition x744' : StateX := mkStateX (at' [(1, n1')] n5') [] [0].
Definition x745' : StateX := mkStateX (at' [(0, n4')] n5') [(Full 0 1)] [0].
Definition x746' : StateX := mkStateX (at' [(0, n2')] n8') [(Full 0 0); (Full 1 0); (Full 1 1)] [].
Definition x747' : StateX := mkStateX (at' [(1, n11')] n9') [(Full 1 1)] [0; 1].
Definition x748' : StateX := mkStateX (at' [(0, n10')] n4') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [].
Definition x749' : StateX := mkStateX (at' [(0, n6')] n9') [(Full 0 1)] [1].
Definition x750' : StateX := mkStateX (at' [(0, n0')] n7') [(Full 0 1); (Full 1 1)] [].
Definition x751' : StateX := mkStateX (at' [(0, n10')] n6') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x752' : StateX := mkStateX (at' [(0, n10')] n7') [(Full 0 1); (Full 1 1)] [].
Definition x753' : StateX := mkStateX (at' [(1, n1')] n8') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x754' : StateX := mkStateX (at' [(1, n3')] n6') [(Full 0 0); (Full 1 0)] [0; 1].
Definition x755' : StateX := mkStateX (at' [(0, n10')] n3') [(Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x756' : StateX := mkStateX (at' [(1, n0')] n10') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [].
Definition x757' : StateX := mkStateX (at' [(0, n8')] n9') [(Full 0 0); (Full 1 0); (Full 1 1)] [1].
Definition x758' : StateX := mkStateX (at' [(0, n1')] n7') [(Full 0 1); (Full 1 1)] [1].
Definition x759' : StateX := mkStateX (at' [(1, n11')] n2') [(Full 1 1)] [1].
Definition x760' : StateX := mkStateX (at' [(0, n10')] n2') [(Full 1 0)] [].
Definition x761' : StateX := mkStateX (at' [(1, n0')] n1') [] [1].
Definition x762' : StateX := mkStateX (at' [(0, n1')] n7') [] [].
Definition x763' : StateX := mkStateX (at' [(0, n1')] n6') [(Full 1 0); (Full 1 1)] [0].
Definition x764' : StateX := mkStateX (at' [(1, n1')] n9') [(Full 0 0)] [].
Definition x765' : StateX := mkStateX (at' [(1, n1')] n2') [(Full 0 0); (Full 1 0); (Full 1 1)] [1].
Definition x766' : StateX := mkStateX (at' [(0, n2')] n6') [(Full 0 0); (Full 1 0)] [0; 1].
Definition x767' : StateX := mkStateX (at' [(0, n10')] n3') [(Full 1 0); (Full 1 1)] [0; 1].
Definition x768' : StateX := mkStateX (at' [(0, n0')] n8') [(Full 0 1); (Full 1 1)] [1].
Definition x769' : StateX := mkStateX (at' [(0, n2')] n9') [(Full 0 1)] [0; 1].
Definition x770' : StateX := mkStateX (at' [(1, n3')] n6') [(Full 0 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x771' : StateX := mkStateX (at' [(0, n4')] n6') [(Full 0 0); (Full 1 0); (Full 0 1)] [0; 1].
Definition x772' : StateX := mkStateX (at' [(0, n10')] n2') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [1].
Definition x773' : StateX := mkStateX (at' [(1, n3')] n4') [(Full 0 0); (Full 1 0); (Full 0 1)] [0; 1].
Definition x774' : StateX := mkStateX (fun _ : Z => n8') [(Full 0 0); (Full 1 1)] [1].
Definition x775' : StateX := mkStateX (at' [(0, n1')] n6') [(Full 1 0); (Full 0 1)] [0].
Definition x776' : StateX := mkStateX (at' [(0, n2')] n4') [(Full 0 0); (Full 1 0)] [0].
Definition x777' : StateX := mkStateX (at' [(1, n0')] n2') [] [1].
Definition x778' : StateX := mkStateX (at' [(0, n2')] n7') [(Full 0 1)] [1].
Definition x779' : StateX := mkStateX (at' [(1, n4')] n8') [(Full 0 0); (Full 1 0); (Full 1 1)] [0; 1].
Definition x780' : StateX := mkStateX (at' [(0, n0')] n10') [(Full 0 0); (Full 1 0); (Full 1 1)] [].
Definition x781' : StateX := mkStateX (at' [(1, n10')] n6') [(Full 0 1)] [1].
Definition x782' : StateX := mkStateX (at' [(0, n2')] n3') [(Full 0 1); (Full 1 1)] [0; 1].
Definition x783' : StateX := mkStateX (at' [(0, n0')] n6') [(Full 1 1)] [0].
Definition x784' : StateX := mkStateX (at' [(1, n11')] n6') [(Full 0 0); (Full 1 1)] [].
Definition x785' : StateX := mkStateX (at' [(1, n1')] n8') [(Full 1 0); (Full 1 1)] [0; 1].
Definition x786' : StateX := mkStateX (at' [(1, n3')] n7') [(Full 0 0); (Full 0 1)] [0; 1].
Definition x787' : StateX := mkStateX (at' [(1, n11')] n2') [] [1].
Definition x788' : StateX := mkStateX (at' [(0, n7')] n9') [(Full 0 0); (Full 1 0)] [0].
Definition x789' : StateX := mkStateX (at' [(1, n0')] n1') [] [0].
Definition x790' : StateX := mkStateX (at' [(0, n2')] n8') [(Full 0 0); (Full 1 0)] [0].
Definition x791' : StateX := mkStateX (at' [(1, n0')] n9') [(Full 0 0); (Full 1 0)] [0].
Definition x792' : StateX := mkStateX (at' [(1, n3')] n9') [] [1].
Definition x793' : StateX := mkStateX (at' [(0, n0')] n5') [(Full 1 0)] [0].
Definition x794' : StateX := mkStateX (at' [(1, n5')] n7') [(Full 0 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x795' : StateX := mkStateX (at' [(1, n10')] n4') [(Full 1 0); (Full 0 1); (Full 1 1)] [0].
Definition x796' : StateX := mkStateX (at' [(1, n10')] n5') [(Full 1 0)] [].
Definition x797' : StateX := mkStateX (at' [(0, n0')] n7') [(Full 0 1)] [0].
Definition x798' : StateX := mkStateX (at' [(0, n8')] n9') [(Full 0 0); (Full 1 0); (Full 0 1)] [0].
Definition x799' : StateX := mkStateX (at' [(0, n10')] n11') [(Full 0 0); (Full 1 0)] [0].
Definition x800' : StateX := mkStateX (at' [(1, n1')] n11') [(Full 0 1); (Full 1 1)] [].
Definition x801' : StateX := mkStateX (at' [(0, n0')] n3') [(Full 0 0); (Full 1 0); (Full 0 1)] [0; 1].
Definition x802' : StateX := mkStateX (at' [(0, n0')] n7') [] [1].
Definition x803' : StateX := mkStateX (at' [(1, n11')] n2') [] [0; 1].
Definition x804' : StateX := mkStateX (at' [(1, n0')] n10') [(Full 0 0); (Full 1 0)] [].
Definition x805' : StateX := mkStateX (at' [(1, n1')] n8') [(Full 0 0); (Full 0 1)] [0; 1].
Definition x806' : StateX := mkStateX (at' [(0, n7')] n8') [(Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x807' : StateX := mkStateX (at' [(0, n0')] n6') [(Full 0 0)] [0].
Definition x808' : StateX := mkStateX (at' [(1, n3')] n9') [(Full 0 1)] [].
Definition x809' : StateX := mkStateX (at' [(1, n1')] n3') [(Full 0 0); (Full 1 0)] [0; 1].
Definition x810' : StateX := mkStateX (at' [(0, n2')] n8') [(Full 1 1)] [0].
Definition x811' : StateX := mkStateX (at' [(1, n11')] n3') [(Full 0 1); (Full 1 1)] [0; 1].
Definition x812' : StateX := mkStateX (at' [(1, n10')] n5') [(Full 0 1)] [].
Definition x813' : StateX := mkStateX (at' [(1, n1')] n2') [(Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x814' : StateX := mkStateX (at' [(1, n6')] n8') [(Full 0 0); (Full 0 1)] [0; 1].
Definition x815' : StateX := mkStateX (at' [(1, n0')] n5') [(Full 1 0); (Full 0 1)] [0; 1].
Definition x816' : StateX := mkStateX (at' [(0, n10')] n2') [(Full 0 0)] [].
Definition x817' : StateX := mkStateX (at' [(0, n0')] n1') [(Full 1 1)] [0].
Definition x818' : StateX := mkStateX (fun _ : Z => n3') [(Full 0 0); (Full 0 1)] [0; 1].
Definition x819' : StateX := mkStateX (at' [(1, n0')] n10') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [1].
Definition x820' : StateX := mkStateX (at' [(1, n11')] n8') [(Full 1 0); (Full 0 1)] [0].
Definition x821' : StateX := mkStateX (at' [(1, n1')] n8') [(Full 0 0); (Full 1 1)] [0; 1].
Definition x822' : StateX := mkStateX (fun _ : Z => n6') [(Full 1 0); (Full 0 1); (Full 1 1)] [0].
Definition x823' : StateX := mkStateX (at' [(0, n10')] n9') [(Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x824' : StateX := mkStateX (fun _ : Z => n11') [(Full 1 0)] [].
Definition x825' : StateX := mkStateX (at' [(1, n1')] n3') [(Full 1 0); (Full 0 1)] [1].
Definition x826' : StateX := mkStateX (at' [(1, n3')] n5') [(Full 0 0); (Full 1 0)] [1].
Definition x827' : StateX := mkStateX (at' [(0, n10')] n7') [(Full 0 0); (Full 1 0)] [0; 1].
Definition x828' : StateX := mkStateX (at' [(0, n4')] n6') [(Full 0 1); (Full 1 1)] [].
Definition x829' : StateX := mkStateX (at' [(1, n0')] n6') [(Full 1 0)] [1].
Definition x830' : StateX := mkStateX (at' [(0, n3')] n6') [(Full 0 0); (Full 1 0); (Full 1 1)] [].
Definition x831' : StateX := mkStateX (at' [(0, n4')] n6') [(Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x832' : StateX := mkStateX (at' [(1, n0')] n7') [] [].
Definition x833' : StateX := mkStateX (at' [(1, n1')] n6') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [1].
Definition x834' : StateX := mkStateX (fun _ : Z => n2') [(Full 0 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x835' : StateX := mkStateX (at' [(1, n11')] n8') [] [0; 1].
Definition x836' : StateX := mkStateX (at' [(1, n1')] n10') [(Full 0 0)] [].
Definition x837' : StateX := mkStateX (at' [(0, n0')] n1') [(Full 0 1)] [1].
Definition x838' : StateX := mkStateX (at' [(1, n7')] n8') [(Full 0 0)] [].
Definition x839' : StateX := mkStateX (at' [(1, n11')] n8') [(Full 0 1)] [0; 1].
Definition x840' : StateX := mkStateX (at' [(1, n1')] n7') [(Full 0 0)] [].
Definition x841' : StateX := mkStateX (at' [(0, n0')] n5') [(Full 0 0); (Full 1 0); (Full 0 1)] [0].
Definition x842' : StateX := mkStateX (at' [(1, n2')] n8') [(Full 0 0); (Full 1 1)] [0; 1].
Definition x843' : StateX := mkStateX (at' [(0, n2')] n4') [(Full 0 1)] [1].
Definition x844' : StateX := mkStateX (at' [(1, n1')] n5') [(Full 1 0)] [0].
Definition x845' : StateX := mkStateX (fun _ : Z => n0') [(Full 0 1)] [1].
Definition x846' : StateX := mkStateX (at' [(0, n11')] n2') [] [].
Definition x847' : StateX := mkStateX (at' [(0, n0')] n11') [(Full 0 0); (Full 1 1)] [1].
Definition x848' : StateX := mkStateX (at' [(0, n0')] n4') [] [].
Definition x849' : StateX := mkStateX (at' [(0, n0')] n1') [(Full 0 0); (Full 0 1); (Full 1 1)] [1].
Definition x850' : StateX := mkStateX (at' [(1, n1')] n2') [(Full 0 0); (Full 0 1)] [0].
Definition x851' : StateX := mkStateX (at' [(1, n0')] n7') [(Full 0 1); (Full 1 1)] [1].
Definition x852' : StateX := mkStateX (at' [(1, n11')] n6') [(Full 1 0); (Full 0 1)] [0].
Definition x853' : StateX := mkStateX (at' [(0, n2')] n9') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x854' : StateX := mkStateX (at' [(0, n5')] n6') [(Full 0 0); (Full 1 0)] [0; 1].
Definition x855' : StateX := mkStateX (at' [(0, n10')] n9') [] [1].
Definition x856' : StateX := mkStateX (at' [(0, n10')] n2') [(Full 0 0); (Full 1 0)] [].
Definition x857' : StateX := mkStateX (at' [(1, n1')] n2') [(Full 0 0); (Full 1 0); (Full 0 1)] [0; 1].
Definition x858' : StateX := mkStateX (at' [(0, n2')] n3') [(Full 1 0); (Full 0 1); (Full 1 1)] [0].
Definition x859' : StateX := mkStateX (at' [(1, n1')] n4') [(Full 0 0); (Full 1 0); (Full 0 1)] [0; 1].
Definition x860' : StateX := mkStateX (at' [(1, n10')] n9') [(Full 1 1)] [].
Definition x861' : StateX := mkStateX (at' [(0, n6')] n9') [(Full 0 0); (Full 1 0); (Full 0 1)] [1].
Definition x862' : StateX := mkStateX (at' [(0, n2')] n9') [(Full 0 0); (Full 1 0); (Full 1 1)] [0].
Definition x863' : StateX := mkStateX (at' [(1, n11')] n8') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x864' : StateX := mkStateX (at' [(1, n7')] n9') [(Full 1 0)] [1].
Definition x865' : StateX := mkStateX (at' [(1, n1')] n6') [(Full 0 0); (Full 1 0)] [0; 1].
Definition x866' : StateX := mkStateX (at' [(1, n3')] n5') [] [1].
Definition x867' : StateX := mkStateX (at' [(1, n1')] n7') [(Full 1 0); (Full 0 1)] [1].
Definition x868' : StateX := mkStateX (fun _ : Z => n9') [(Full 0 0); (Full 1 0); (Full 0 1)] [].
Definition x869' : StateX := mkStateX (at' [(0, n11')] n3') [(Full 0 1); (Full 1 1)] [0].
Definition x870' : StateX := mkStateX (at' [(1, n3')] n7') [(Full 0 0); (Full 1 0); (Full 1 1)] [0; 1].
Definition x871' : StateX := mkStateX (at' [(0, n5')] n9') [(Full 0 0); (Full 1 0); (Full 0 1)] [0; 1].
Definition x872' : StateX := mkStateX (at' [(1, n3')] n4') [(Full 0 1); (Full 1 1)] [0].
Definition x873' : StateX := mkStateX (fun _ : Z => n8') [(Full 0 1); (Full 1 1)] [0].
Definition x874' : StateX := mkStateX (at' [(0, n0')] n9') [(Full 0 0); (Full 1 0)] [0].
Definition x875' : StateX := mkStateX (at' [(0, n0')] n5') [(Full 1 1)] [0].
Definition x876' : StateX := mkStateX (at' [(0, n0')] n5') [(Full 1 0)] [].
Definition x877' : StateX := mkStateX (at' [(1, n1')] n11') [] [1].
Definition x878' : StateX := mkStateX (fun _ : Z => n1') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [1].
Definition x879' : StateX := mkStateX (at' [(0, n2')] n7') [(Full 0 0)] [0; 1].
Definition x880' : StateX := mkStateX (at' [(0, n4')] n6') [(Full 0 0); (Full 1 0); (Full 1 1)] [0; 1].
Definition x881' : StateX := mkStateX (at' [(0, n0')] n2') [(Full 0 0); (Full 1 0); (Full 1 1)] [0; 1].
Definition x882' : StateX := mkStateX (at' [(0, n5')] n7') [(Full 1 0); (Full 1 1)] [1].
Definition x883' : StateX := mkStateX (at' [(1, n1')] n5') [(Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x884' : StateX := mkStateX (at' [(1, n1')] n6') [(Full 0 0); (Full 1 0); (Full 0 1)] [1].
Definition x885' : StateX := mkStateX (fun _ : Z => n8') [] [].
Definition x886' : StateX := mkStateX (at' [(1, n3')] n9') [(Full 0 0)] [0].
Definition x887' : StateX := mkStateX (at' [(0, n0')] n7') [(Full 0 0)] [0; 1].
Definition x888' : StateX := mkStateX (at' [(0, n4')] n7') [(Full 1 1)] [1].
Definition x889' : StateX := mkStateX (at' [(0, n10')] n5') [(Full 0 0); (Full 1 0); (Full 1 1)] [0; 1].
Definition x890' : StateX := mkStateX (at' [(0, n0')] n1') [(Full 0 0); (Full 1 0); (Full 1 1)] [1].
Definition x891' : StateX := mkStateX (at' [(0, n2')] n9') [(Full 1 0); (Full 1 1)] [].
Definition x892' : StateX := mkStateX (at' [(1, n2')] n9') [(Full 0 0)] [0].
Definition x893' : StateX := mkStateX (at' [(1, n1')] n2') [(Full 0 1); (Full 1 1)] [0; 1].
Definition x894' : StateX := mkStateX (at' [(0, n5')] n6') [(Full 0 0); (Full 1 0)] [0].
Definition x895' : StateX := mkStateX (at' [(1, n11')] n6') [(Full 0 0); (Full 1 1)] [1].
Definition x896' : StateX := mkStateX (at' [(0, n0')] n1') [(Full 0 0); (Full 1 0)] [1].
Definition x897' : StateX := mkStateX (at' [(0, n2')] n7') [(Full 0 0); (Full 1 1)] [].
Definition x898' : StateX := mkStateX (at' [(1, n2')] n9') [] [0].
Definition x899' : StateX := mkStateX (at' [(0, n6')] n9') [(Full 1 0); (Full 0 1)] [1].
Definition x900' : StateX := mkStateX (fun _ : Z => n2') [(Full 1 0)] [0; 1].
Definition x901' : StateX := mkStateX (at' [(0, n0')] n6') [(Full 0 0); (Full 1 0)] [0].
Definition x902' : StateX := mkStateX (at' [(0, n0')] n3') [(Full 0 0); (Full 0 1)] [0].
Definition x903' : StateX := mkStateX (fun _ : Z => n8') [(Full 1 1)] [].
Definition x904' : StateX := mkStateX (at' [(0, n10')] n3') [(Full 1 0)] [0].
Definition x905' : StateX := mkStateX (at' [(0, n0')] n7') [(Full 0 1); (Full 1 1)] [0].
Definition x906' : StateX := mkStateX (at' [(1, n3')] n6') [(Full 0 0)] [].
Definition x907' : StateX := mkStateX (at' [(0, n5')] n9') [(Full 1 0)] [0; 1].
Definition x908' : StateX := mkStateX (at' [(0, n11')] n3') [(Full 0 1); (Full 1 1)] [0; 1].
Definition x909' : StateX := mkStateX (at' [(0, n3')] n6') [(Full 1 0)] [0].
Definition x910' : StateX := mkStateX (at' [(0, n4')] n6') [(Full 1 0); (Full 0 1)] [0; 1].
Definition x911' : StateX := mkStateX (at' [(0, n4')] n7') [(Full 0 0)] [0; 1].
Definition x912' : StateX := mkStateX (fun _ : Z => n2') [(Full 1 1)] [0; 1].
Definition x913' : StateX := mkStateX (at' [(0, n10')] n7') [(Full 0 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x914' : StateX := mkStateX (at' [(1, n1')] n2') [(Full 1 0); (Full 0 1)] [0; 1].
Definition x915' : StateX := mkStateX (at' [(0, n2')] n3') [(Full 1 0); (Full 0 1)] [1].
Definition x916' : StateX := mkStateX (at' [(1, n10')] n4') [(Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x917' : StateX := mkStateX (at' [(1, n3')] n4') [(Full 0 0); (Full 0 1)] [0].
Definition x918' : StateX := mkStateX (at' [(1, n5')] n8') [(Full 1 0); (Full 0 1)] [0].
Definition x919' : StateX := mkStateX (at' [(0, n5')] n9') [(Full 1 0); (Full 0 1); (Full 1 1)] [1].
Definition x920' : StateX := mkStateX (at' [(0, n6')] n9') [(Full 1 0); (Full 1 1)] [0; 1].
Definition x921' : StateX := mkStateX (at' [(1, n3')] n8') [(Full 0 0)] [].
Definition x922' : StateX := mkStateX (at' [(1, n11')] n2') [(Full 1 1)] [0; 1].
Definition x923' : StateX := mkStateX (at' [(0, n0')] n1') [(Full 0 1); (Full 1 1)] [1].
Definition x924' : StateX := mkStateX (at' [(0, n2')] n3') [(Full 0 0); (Full 1 0)] [0; 1].
Definition x925' : StateX := mkStateX (at' [(0, n10')] n3') [(Full 0 0); (Full 0 1)] [0; 1].
Definition x926' : StateX := mkStateX (at' [(1, n0')] n6') [(Full 0 1)] [1].
Definition x927' : StateX := mkStateX (at' [(0, n3')] n8') [(Full 0 0)] [0].
Definition x928' : StateX := mkStateX (at' [(1, n1')] n5') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x929' : StateX := mkStateX (at' [(1, n3')] n4') [] [0].
Definition x930' : StateX := mkStateX (at' [(1, n3')] n6') [(Full 0 1)] [1].
Definition x931' : StateX := mkStateX (at' [(0, n10')] n9') [(Full 0 0); (Full 1 0)] [0].
Definition x932' : StateX := mkStateX (at' [(1, n10')] n2') [(Full 0 0)] [0; 1].
Definition x933' : StateX := mkStateX (at' [(0, n5')] n7') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [].
Definition x934' : StateX := mkStateX (at' [(1, n4')] n5') [(Full 0 0); (Full 1 0)] [1].
Definition x935' : StateX := mkStateX (at' [(0, n0')] n1') [(Full 0 0); (Full 1 1)] [1].
Definition x936' : StateX := mkStateX (at' [(0, n8')] n9') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [].
Definition x937' : StateX := mkStateX (at' [(1, n11')] n5') [(Full 1 0); (Full 0 1); (Full 1 1)] [1].
Definition x938' : StateX := mkStateX (at' [(0, n0')] n1') [] [1].
Definition x939' : StateX := mkStateX (at' [(0, n2')] n3') [(Full 0 1); (Full 1 1)] [].
Definition x940' : StateX := mkStateX (at' [(0, n0')] n6') [(Full 1 0); (Full 0 1)] [0].
Definition x941' : StateX := mkStateX (at' [(1, n0')] n6') [(Full 1 0); (Full 0 1)] [1].
Definition x942' : StateX := mkStateX (at' [(1, n0')] n2') [(Full 0 0); (Full 1 1)] [].
Definition x943' : StateX := mkStateX (at' [(0, n0')] n9') [(Full 1 0); (Full 1 1)] [0].
Definition x944' : StateX := mkStateX (at' [(0, n1')] n7') [(Full 0 0)] [0].
Definition x945' : StateX := mkStateX (fun _ : Z => n3') [(Full 1 0); (Full 0 1)] [].
Definition x946' : StateX := mkStateX (at' [(1, n5')] n9') [(Full 0 0); (Full 1 0); (Full 1 1)] [0; 1].
Definition x947' : StateX := mkStateX (at' [(1, n1')] n2') [] [1].
Definition x948' : StateX := mkStateX (at' [(1, n3')] n6') [(Full 0 0); (Full 0 1)] [].
Definition x949' : StateX := mkStateX (at' [(0, n0')] n6') [(Full 1 0); (Full 1 1)] [0; 1].
Definition x950' : StateX := mkStateX (at' [(1, n1')] n3') [(Full 1 0)] [1].
Definition x951' : StateX := mkStateX (at' [(1, n3')] n5') [(Full 0 0)] [1].
Definition x952' : StateX := mkStateX (at' [(0, n2')] n4') [(Full 0 0)] [0; 1].
Definition x953' : StateX := mkStateX (at' [(0, n1')] n3') [(Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x954' : StateX := mkStateX (at' [(1, n6')] n8') [(Full 0 0); (Full 1 1)] [].
Definition x955' : StateX := mkStateX (at' [(0, n10')] n7') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0].
Definition x956' : StateX := mkStateX (fun _ : Z => n0') [(Full 0 0); (Full 1 0)] [1].
Definition x957' : StateX := mkStateX (at' [(1, n2')] n3') [(Full 1 0); (Full 1 1)] [].
Definition x958' : StateX := mkStateX (at' [(0, n10')] n6') [(Full 1 0)] [0; 1].
Definition x959' : StateX := mkStateX (at' [(1, n1')] n2') [(Full 0 0)] [0; 1].
Definition x960' : StateX := mkStateX (at' [(1, n2')] n8') [(Full 0 0); (Full 1 0); (Full 1 1)] [].
Definition x961' : StateX := mkStateX (at' [(1, n1')] n5') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [1].
Definition x962' : StateX := mkStateX (at' [(1, n1')] n2') [] [0; 1].
Definition x963' : StateX := mkStateX (at' [(0, n2')] n9') [] [0].
Definition x964' : StateX := mkStateX (at' [(0, n1')] n6') [(Full 0 0); (Full 1 0); (Full 1 1)] [0; 1].
Definition x965' : StateX := mkStateX (at' [(0, n0')] n3') [(Full 0 0); (Full 1 1)] [0].
Definition x966' : StateX := mkStateX (at' [(1, n3')] n4') [] [].
Definition x967' : StateX := mkStateX (at' [(1, n1')] n7') [(Full 0 1)] [1].
Definition x968' : StateX := mkStateX (at' [(0, n0')] n3') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x969' : StateX := mkStateX (fun _ : Z => n8') [(Full 0 0); (Full 1 0)] [0].
Definition x970' : StateX := mkStateX (at' [(0, n0')] n6') [(Full 1 0); (Full 1 1)] [0].
Definition x971' : StateX := mkStateX (at' [(1, n2')] n4') [(Full 0 1); (Full 1 1)] [0].
Definition x972' : StateX := mkStateX (at' [(1, n10')] n6') [(Full 0 0)] [0].
Definition x973' : StateX := mkStateX (at' [(1, n4')] n5') [(Full 0 0); (Full 1 1)] [0; 1].
Definition x974' : StateX := mkStateX (fun _ : Z => n0') [(Full 0 0); (Full 1 0); (Full 1 1)] [1].
Definition x975' : StateX := mkStateX (at' [(0, n6')] n9') [] [0].
Definition x976' : StateX := mkStateX (at' [(1, n11')] n5') [] [0; 1].
Definition x977' : StateX := mkStateX (fun _ : Z => n0') [(Full 1 1)] [0; 1].
Definition x978' : StateX := mkStateX (at' [(1, n7')] n8') [(Full 0 0); (Full 1 0)] [0; 1].
Definition x979' : StateX := mkStateX (at' [(0, n10')] n11') [(Full 1 0); (Full 0 1); (Full 1 1)] [1].
Definition x980' : StateX := mkStateX (at' [(1, n1')] n3') [] [1].
Definition x981' : StateX := mkStateX (at' [(1, n5')] n7') [(Full 0 1); (Full 1 1)] [0; 1].
Definition x982' : StateX := mkStateX (at' [(0, n0')] n8') [(Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x983' : StateX := mkStateX (at' [(0, n8')] n9') [] [0; 1].
Definition x984' : StateX := mkStateX (at' [(0, n2')] n6') [(Full 0 0); (Full 0 1); (Full 1 1)] [1].
Definition x985' : StateX := mkStateX (at' [(0, n10')] n9') [(Full 0 0)] [0; 1].
Definition x986' : StateX := mkStateX (at' [(0, n2')] n9') [(Full 1 1)] [1].
Definition x987' : StateX := mkStateX (fun _ : Z => n5') [(Full 0 0); (Full 1 0); (Full 1 1)] [0; 1].
Definition x988' : StateX := mkStateX (at' [(1, n1')] n5') [(Full 1 0)] [1].
Definition x989' : StateX := mkStateX (at' [(1, n3')] n4') [] [0; 1].
Definition x990' : StateX := mkStateX (at' [(0, n5')] n8') [(Full 1 0); (Full 0 1)] [0].
Definition x991' : StateX := mkStateX (at' [(1, n0')] n10') [(Full 0 0); (Full 1 0)] [0].
Definition x992' : StateX := mkStateX (at' [(1, n0')] n8') [] [0; 1].
Definition x993' : StateX := mkStateX (at' [(0, n2')] n8') [(Full 0 0); (Full 1 0)] [0; 1].
Definition x994' : StateX := mkStateX (at' [(0, n0')] n6') [(Full 0 0); (Full 1 0); (Full 1 1)] [0].
Definition x995' : StateX := mkStateX (at' [(0, n1')] n5') [(Full 0 0); (Full 1 0); (Full 1 1)] [0; 1].
Definition x996' : StateX := mkStateX (at' [(1, n1')] n2') [(Full 1 0)] [].
Definition x997' : StateX := mkStateX (at' [(1, n8')] n9') [(Full 1 0)] [0].
Definition x998' : StateX := mkStateX (at' [(0, n8')] n9') [(Full 0 0); (Full 1 0)] [0; 1].
Definition x999' : StateX := mkStateX (at' [(1, n10')] n2') [(Full 1 0)] [].
Definition x1000' : StateX := mkStateX (at' [(1, n10')] n7') [(Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1001' : StateX := mkStateX (at' [(0, n2')] n9') [(Full 0 0)] [1].
Definition x1002' : StateX := mkStateX (at' [(0, n4')] n7') [(Full 0 1)] [1].
Definition x1003' : StateX := mkStateX (at' [(1, n11')] n2') [(Full 1 0); (Full 1 1)] [1].
Definition x1004' : StateX := mkStateX (at' [(1, n1')] n6') [(Full 1 0)] [0; 1].
Definition x1005' : StateX := mkStateX (at' [(0, n2')] n7') [(Full 0 1)] [0; 1].
Definition x1006' : StateX := mkStateX (at' [(1, n0')] n4') [(Full 0 1)] [1].
Definition x1007' : StateX := mkStateX (at' [(1, n1')] n8') [(Full 0 0); (Full 1 0); (Full 1 1)] [0; 1].
Definition x1008' : StateX := mkStateX (at' [(1, n2')] n3') [] [0].
Definition x1009' : StateX := mkStateX (at' [(0, n0')] n10') [(Full 1 0)] [0].
Definition x1010' : StateX := mkStateX (at' [(1, n1')] n8') [(Full 0 0); (Full 1 0)] [0; 1].
Definition x1011' : StateX := mkStateX (at' [(0, n0')] n5') [(Full 0 1); (Full 1 1)] [].
Definition x1012' : StateX := mkStateX (at' [(0, n10')] n7') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1013' : StateX := mkStateX (at' [(1, n1')] n3') [(Full 0 0); (Full 0 1)] [0; 1].
Definition x1014' : StateX := mkStateX (fun _ : Z => n8') [(Full 0 0); (Full 0 1)] [0].
Definition x1015' : StateX := mkStateX (at' [(1, n2')] n9') [(Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1016' : StateX := mkStateX (at' [(1, n1')] n6') [(Full 1 0); (Full 0 1)] [0; 1].
Definition x1017' : StateX := mkStateX (fun _ : Z => n7') [(Full 0 0)] [0; 1].
Definition x1018' : StateX := mkStateX (at' [(0, n4')] n9') [(Full 0 0)] [0; 1].
Definition x1019' : StateX := mkStateX (at' [(0, n0')] n3') [(Full 1 0); (Full 0 1); (Full 1 1)] [0].
Definition x1020' : StateX := mkStateX (fun _ : Z => n3') [(Full 1 0); (Full 0 1)] [0; 1].
Definition x1021' : StateX := mkStateX (at' [(0, n0')] n11') [(Full 0 0)] [0].
Definition x1022' : StateX := mkStateX (at' [(1, n1')] n6') [(Full 1 0); (Full 0 1)] [1].
Definition x1023' : StateX := mkStateX (at' [(0, n4')] n5') [(Full 1 0); (Full 0 1)] [].
Definition x1024' : StateX := mkStateX (at' [(0, n10')] n2') [(Full 1 0)] [0].
Definition x1025' : StateX := mkStateX (at' [(0, n4')] n7') [(Full 0 1); (Full 1 1)] [0].
Definition x1026' : StateX := mkStateX (at' [(0, n2')] n6') [] [].
Definition x1027' : StateX := mkStateX (at' [(1, n11')] n2') [(Full 0 0); (Full 1 0); (Full 1 1)] [0; 1].
Definition x1028' : StateX := mkStateX (at' [(0, n11')] n5') [(Full 0 0); (Full 0 1)] [0; 1].
Definition x1029' : StateX := mkStateX (fun _ : Z => n6') [(Full 1 0)] [0; 1].
Definition x1030' : StateX := mkStateX (at' [(0, n0')] n4') [] [1].
Definition x1031' : StateX := mkStateX (at' [(0, n0')] n7') [] [0].
Definition x1032' : StateX := mkStateX (at' [(1, n3')] n8') [(Full 0 0); (Full 1 0)] [].
Definition x1033' : StateX := mkStateX (at' [(0, n0')] n9') [(Full 1 0)] [0].
Definition x1034' : StateX := mkStateX (at' [(0, n2')] n9') [(Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1035' : StateX := mkStateX (at' [(0, n2')] n3') [(Full 0 0)] [].
Definition x1036' : StateX := mkStateX (at' [(1, n0')] n5') [(Full 1 0); (Full 0 1)] [1].
Definition x1037' : StateX := mkStateX (at' [(0, n0')] n7') [(Full 0 1); (Full 1 1)] [0; 1].
Definition x1038' : StateX := mkStateX (fun _ : Z => n6') [(Full 0 0); (Full 1 0); (Full 1 1)] [0; 1].
Definition x1039' : StateX := mkStateX (at' [(0, n1')] n11') [(Full 0 0)] [0; 1].
Definition x1040' : StateX := mkStateX (at' [(1, n1')] n8') [(Full 0 0); (Full 1 0); (Full 1 1)] [1].
Definition x1041' : StateX := mkStateX (at' [(0, n5')] n6') [(Full 0 1); (Full 1 1)] [1].
Definition x1042' : StateX := mkStateX (at' [(0, n10')] n2') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1043' : StateX := mkStateX (at' [(0, n11')] n7') [(Full 1 1)] [0; 1].
Definition x1044' : StateX := mkStateX (at' [(1, n2')] n3') [(Full 1 0)] [1].
Definition x1045' : StateX := mkStateX (at' [(1, n1')] n10') [(Full 0 1); (Full 1 1)] [0].
Definition x1046' : StateX := mkStateX (at' [(1, n1')] n2') [(Full 0 0); (Full 1 0); (Full 1 1)] [0; 1].
Definition x1047' : StateX := mkStateX (at' [(1, n3')] n5') [(Full 1 0)] [0; 1].
Definition x1048' : StateX := mkStateX (at' [(0, n1')] n6') [(Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1049' : StateX := mkStateX (at' [(1, n0')] n8') [(Full 0 1)] [1].
Definition x1050' : StateX := mkStateX (at' [(1, n7')] n8') [(Full 1 0); (Full 1 1)] [1].
Definition x1051' : StateX := mkStateX (at' [(1, n1')] n5') [(Full 0 0); (Full 1 0); (Full 0 1)] [0; 1].
Definition x1052' : StateX := mkStateX (at' [(0, n0')] n5') [(Full 0 1)] [0; 1].
Definition x1053' : StateX := mkStateX (at' [(0, n4')] n7') [(Full 0 0); (Full 0 1); (Full 1 1)] [1].
Definition x1054' : StateX := mkStateX (at' [(1, n0')] n4') [(Full 1 1)] [1].
Definition x1055' : StateX := mkStateX (at' [(0, n1')] n3') [(Full 1 1)] [0; 1].
Definition x1056' : StateX := mkStateX (at' [(0, n5')] n7') [(Full 0 0); (Full 0 1)] [0; 1].
Definition x1057' : StateX := mkStateX (at' [(0, n10')] n8') [(Full 0 0); (Full 1 0); (Full 1 1)] [0; 1].
Definition x1058' : StateX := mkStateX (at' [(0, n2')] n9') [] [0; 1].
Definition x1059' : StateX := mkStateX (at' [(0, n2')] n8') [(Full 0 0); (Full 1 0); (Full 1 1)] [0; 1].
Definition x1060' : StateX := mkStateX (at' [(1, n2')] n9') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0].
Definition x1061' : StateX := mkStateX (at' [(1, n3')] n4') [(Full 0 1); (Full 1 1)] [0; 1].
Definition x1062' : StateX := mkStateX (fun _ : Z => n6') [(Full 0 1)] [0; 1].
Definition x1063' : StateX := mkStateX (at' [(0, n4')] n6') [(Full 0 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1064' : StateX := mkStateX (at' [(1, n0')] n3') [(Full 0 0); (Full 1 0); (Full 1 1)] [0; 1].
Definition x1065' : StateX := mkStateX (at' [(1, n7')] n8') [(Full 1 0); (Full 1 1)] [0; 1].
Definition x1066' : StateX := mkStateX (at' [(1, n0')] n5') [(Full 1 0); (Full 1 1)] [1].
Definition x1067' : StateX := mkStateX (at' [(1, n0')] n2') [(Full 0 1); (Full 1 1)] [1].
Definition x1068' : StateX := mkStateX (at' [(0, n3')] n9') [(Full 0 0); (Full 1 0); (Full 0 1)] [0].
Definition x1069' : StateX := mkStateX (at' [(1, n11')] n6') [(Full 0 0)] [1].
Definition x1070' : StateX := mkStateX (at' [(0, n0')] n3') [(Full 0 0); (Full 0 1); (Full 1 1)] [0].
Definition x1071' : StateX := mkStateX (at' [(1, n3')] n5') [(Full 1 0)] [].
Definition x1072' : StateX := mkStateX (at' [(0, n0')] n9') [(Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1073' : StateX := mkStateX (at' [(0, n11')] n3') [] [0].
Definition x1074' : StateX := mkStateX (at' [(1, n6')] n8') [(Full 0 1); (Full 1 1)] [1].
Definition x1075' : StateX := mkStateX (at' [(1, n1')] n4') [] [1].
Definition x1076' : StateX := mkStateX (at' [(0, n8')] n9') [(Full 0 0); (Full 0 1)] [0; 1].
Definition x1077' : StateX := mkStateX (fun _ : Z => n3') [(Full 1 1)] [0; 1].
Definition x1078' : StateX := mkStateX (at' [(0, n4')] n6') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1079' : StateX := mkStateX (at' [(0, n11')] n2') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1080' : StateX := mkStateX (at' [(1, n2')] n3') [(Full 1 1)] [].
Definition x1081' : StateX := mkStateX (at' [(1, n11')] n8') [(Full 0 0); (Full 1 1)] [0; 1].
Definition x1082' : StateX := mkStateX (at' [(0, n4')] n7') [(Full 1 1)] [0; 1].
Definition x1083' : StateX := mkStateX (at' [(0, n2')] n5') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0].
Definition x1084' : StateX := mkStateX (at' [(1, n1')] n5') [] [1].
Definition x1085' : StateX := mkStateX (at' [(1, n3')] n4') [(Full 0 0)] [0].
Definition x1086' : StateX := mkStateX (fun _ : Z => n5') [(Full 0 1); (Full 1 1)] [0; 1].
Definition x1087' : StateX := mkStateX (at' [(1, n10')] n9') [(Full 0 0)] [1].
Definition x1088' : StateX := mkStateX (at' [(0, n11')] n3') [(Full 0 1)] [0; 1].
Definition x1089' : StateX := mkStateX (at' [(1, n3')] n5') [(Full 0 1); (Full 1 1)] [0; 1].
Definition x1090' : StateX := mkStateX (at' [(1, n1')] n5') [(Full 1 0); (Full 0 1)] [1].
Definition x1091' : StateX := mkStateX (at' [(1, n0')] n6') [(Full 1 0)] [0; 1].
Definition x1092' : StateX := mkStateX (at' [(1, n2')] n4') [(Full 0 0); (Full 0 1); (Full 1 1)] [1].
Definition x1093' : StateX := mkStateX (at' [(0, n0')] n11') [(Full 0 0)] [1].
Definition x1094' : StateX := mkStateX (at' [(1, n1')] n6') [(Full 0 0); (Full 1 0)] [1].
Definition x1095' : StateX := mkStateX (at' [(0, n4')] n7') [(Full 0 1)] [].
Definition x1096' : StateX := mkStateX (at' [(1, n1')] n4') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1097' : StateX := mkStateX (at' [(0, n0')] n1') [] [0; 1].
Definition x1098' : StateX := mkStateX (at' [(0, n2')] n5') [(Full 0 0)] [0].
Definition x1099' : StateX := mkStateX (at' [(1, n11')] n4') [(Full 1 1)] [1].
Definition x1100' : StateX := mkStateX (at' [(1, n10')] n2') [(Full 0 0); (Full 1 1)] [0; 1].
Definition x1101' : StateX := mkStateX (at' [(0, n2')] n7') [(Full 1 0); (Full 1 1)] [1].
Definition x1102' : StateX := mkStateX (at' [(0, n10')] n3') [(Full 1 1)] [0; 1].
Definition x1103' : StateX := mkStateX (at' [(0, n11')] n5') [(Full 0 0); (Full 1 1)] [0].
Definition x1104' : StateX := mkStateX (at' [(0, n2')] n6') [(Full 0 1); (Full 1 1)] [0; 1].
Definition x1105' : StateX := mkStateX (at' [(0, n4')] n6') [(Full 0 0); (Full 0 1)] [0; 1].
Definition x1106' : StateX := mkStateX (at' [(0, n1')] n3') [(Full 0 1)] [0; 1].
Definition x1107' : StateX := mkStateX (fun _ : Z => n2') [(Full 0 0); (Full 0 1); (Full 1 1)] [].
Definition x1108' : StateX := mkStateX (at' [(1, n11')] n8') [] [1].
Definition x1109' : StateX := mkStateX (at' [(1, n0')] n6') [(Full 0 0); (Full 1 0)] [0; 1].
Definition x1110' : StateX := mkStateX (fun _ : Z => n7') [(Full 1 0); (Full 0 1)] [0; 1].
Definition x1111' : StateX := mkStateX (at' [(0, n10')] n7') [(Full 0 0); (Full 1 0); (Full 1 1)] [0; 1].
Definition x1112' : StateX := mkStateX (at' [(1, n1')] n2') [(Full 1 0); (Full 1 1)] [0; 1].
Definition x1113' : StateX := mkStateX (fun _ : Z => n2') [(Full 1 0)] [1].
Definition x1114' : StateX := mkStateX (at' [(0, n2')] n4') [(Full 0 1); (Full 1 1)] [0; 1].
Definition x1115' : StateX := mkStateX (at' [(0, n0')] n1') [(Full 0 0); (Full 1 0); (Full 1 1)] [0; 1].
Definition x1116' : StateX := mkStateX (at' [(0, n5')] n6') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0].
Definition x1117' : StateX := mkStateX (at' [(1, n3')] n9') [(Full 0 1)] [0; 1].
Definition x1118' : StateX := mkStateX (at' [(1, n1')] n2') [(Full 0 0); (Full 1 0)] [1].
Definition x1119' : StateX := mkStateX (at' [(1, n3')] n8') [(Full 1 1)] [].
Definition x1120' : StateX := mkStateX (at' [(1, n1')] n5') [(Full 0 0); (Full 0 1); (Full 1 1)] [1].
Definition x1121' : StateX := mkStateX (at' [(0, n1')] n7') [(Full 0 1); (Full 1 1)] [0; 1].
Definition x1122' : StateX := mkStateX (at' [(1, n0')] n2') [] [].
Definition x1123' : StateX := mkStateX (at' [(1, n10')] n9') [(Full 1 1)] [1].
Definition x1124' : StateX := mkStateX (at' [(1, n0')] n8') [(Full 0 0); (Full 1 0)] [0; 1].
Definition x1125' : StateX := mkStateX (at' [(1, n6')] n8') [(Full 0 0); (Full 1 0)] [].
Definition x1126' : StateX := mkStateX (at' [(0, n0')] n6') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1127' : StateX := mkStateX (at' [(0, n1')] n3') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1128' : StateX := mkStateX (at' [(0, n2')] n3') [(Full 1 0)] [].
Definition x1129' : StateX := mkStateX (at' [(0, n4')] n8') [(Full 0 0); (Full 1 0); (Full 1 1)] [0; 1].
Definition x1130' : StateX := mkStateX (at' [(0, n0')] n3') [(Full 0 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1131' : StateX := mkStateX (at' [(1, n10')] n8') [] [0].
Definition x1132' : StateX := mkStateX (at' [(0, n10')] n2') [(Full 0 0); (Full 1 0); (Full 1 1)] [0; 1].
Definition x1133' : StateX := mkStateX (at' [(0, n1')] n7') [(Full 1 1)] [0; 1].
Definition x1134' : StateX := mkStateX (at' [(0, n0')] n1') [(Full 1 0); (Full 0 1)] [].
Definition x1135' : StateX := mkStateX (at' [(1, n1')] n4') [(Full 0 1); (Full 1 1)] [1].
Definition x1136' : StateX := mkStateX (at' [(0, n1')] n3') [(Full 0 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1137' : StateX := mkStateX (at' [(1, n2')] n8') [(Full 0 0); (Full 1 0); (Full 0 1)] [0].
Definition x1138' : StateX := mkStateX (at' [(1, n11')] n2') [(Full 1 0)] [0; 1].
Definition x1139' : StateX := mkStateX (at' [(0, n4')] n5') [] [0; 1].
Definition x1140' : StateX := mkStateX (at' [(1, n2')] n5') [(Full 0 0); (Full 1 0); (Full 0 1)] [0; 1].
Definition x1141' : StateX := mkStateX (at' [(1, n0')] n5') [(Full 0 1)] [1].
Definition x1142' : StateX := mkStateX (at' [(1, n1')] n8') [(Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1143' : StateX := mkStateX (at' [(1, n2')] n3') [(Full 0 0); (Full 1 0); (Full 1 1)] [0; 1].
Definition x1144' : StateX := mkStateX (at' [(1, n1')] n10') [(Full 0 0); (Full 1 0); (Full 0 1)] [0; 1].
Definition x1145' : StateX := mkStateX (at' [(0, n4')] n7') [(Full 0 1)] [0].
Definition x1146' : StateX := mkStateX (at' [(1, n7')] n8') [(Full 0 1)] [].
Definition x1147' : StateX := mkStateX (at' [(0, n0')] n9') [(Full 0 1)] [0].
Definition x1148' : StateX := mkStateX (at' [(0, n0')] n2') [(Full 0 1)] [0; 1].
Definition x1149' : StateX := mkStateX (at' [(1, n6')] n8') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0].
Definition x1150' : StateX := mkStateX (at' [(1, n0')] n7') [(Full 1 0); (Full 0 1)] [1].
Definition x1151' : StateX := mkStateX (at' [(0, n0')] n3') [(Full 0 0); (Full 1 0)] [0].
Definition x1152' : StateX := mkStateX (at' [(0, n2')] n3') [(Full 1 0); (Full 1 1)] [].
Definition x1153' : StateX := mkStateX (at' [(1, n1')] n4') [(Full 1 0)] [0; 1].
Definition x1154' : StateX := mkStateX (at' [(0, n0')] n7') [] [0; 1].
Definition x1155' : StateX := mkStateX (fun _ : Z => n2') [(Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1156' : StateX := mkStateX (at' [(0, n10')] n6') [(Full 0 0); (Full 1 0); (Full 0 1)] [0; 1].
Definition x1157' : StateX := mkStateX (fun _ : Z => n0') [(Full 1 0)] [1].
Definition x1158' : StateX := mkStateX (at' [(1, n2')] n8') [(Full 0 0); (Full 0 1); (Full 1 1)] [1].
Definition x1159' : StateX := mkStateX (at' [(1, n1')] n4') [(Full 0 1)] [1].
Definition x1160' : StateX := mkStateX (at' [(0, n0')] n7') [(Full 1 1)] [0].
Definition x1161' : StateX := mkStateX (at' [(1, n5')] n7') [(Full 0 0); (Full 0 1)] [1].
Definition x1162' : StateX := mkStateX (at' [(1, n0')] n4') [] [1].
Definition x1163' : StateX := mkStateX (at' [(1, n2')] n4') [(Full 1 0); (Full 0 1)] [0].
Definition x1164' : StateX := mkStateX (at' [(0, n2')] n5') [(Full 1 0); (Full 1 1)] [0].
Definition x1165' : StateX := mkStateX (at' [(0, n10')] n2') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0].
Definition x1166' : StateX := mkStateX (at' [(0, n0')] n7') [(Full 1 0); (Full 0 1); (Full 1 1)] [1].
Definition x1167' : StateX := mkStateX (at' [(1, n4')] n8') [(Full 0 0)] [0; 1].
Definition x1168' : StateX := mkStateX (fun _ : Z => n2') [(Full 0 0); (Full 0 1)] [0; 1].
Definition x1169' : StateX := mkStateX (at' [(0, n5')] n9') [(Full 1 0); (Full 0 1)] [0; 1].
Definition x1170' : StateX := mkStateX (at' [(1, n7')] n8') [] [].
Definition x1171' : StateX := mkStateX (at' [(1, n11')] n2') [(Full 0 0); (Full 1 0); (Full 0 1)] [0; 1].
Definition x1172' : StateX := mkStateX (at' [(1, n1')] n6') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [].
Definition x1173' : StateX := mkStateX (at' [(0, n10')] n9') [(Full 0 0); (Full 1 0); (Full 1 1)] [0].
Definition x1174' : StateX := mkStateX (at' [(1, n3')] n7') [(Full 0 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1175' : StateX := mkStateX (at' [(1, n1')] n4') [(Full 0 0); (Full 1 0)] [0].
Definition x1176' : StateX := mkStateX (at' [(1, n1')] n2') [(Full 0 0)] [].
Definition x1177' : StateX := mkStateX (fun _ : Z => n4') [(Full 0 0); (Full 1 1)] [0; 1].
Definition x1178' : StateX := mkStateX (at' [(1, n3')] n7') [(Full 0 0); (Full 0 1); (Full 1 1)] [0].
Definition x1179' : StateX := mkStateX (at' [(0, n10')] n9') [(Full 0 0); (Full 1 0)] [0; 1].
Definition x1180' : StateX := mkStateX (fun _ : Z => n5') [(Full 0 0); (Full 0 1); (Full 1 1)] [1].
Definition x1181' : StateX := mkStateX (at' [(1, n1')] n4') [(Full 1 1)] [1].
Definition x1182' : StateX := mkStateX (at' [(0, n2')] n6') [(Full 1 1)] [0; 1].
Definition x1183' : StateX := mkStateX (at' [(1, n1')] n4') [(Full 0 1); (Full 1 1)] [0].
Definition x1184' : StateX := mkStateX (at' [(0, n5')] n6') [(Full 1 0); (Full 0 1); (Full 1 1)] [0].
Definition x1185' : StateX := mkStateX (at' [(1, n1')] n5') [(Full 0 1)] [0; 1].
Definition x1186' : StateX := mkStateX (at' [(1, n6')] n8') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [].
Definition x1187' : StateX := mkStateX (at' [(1, n0')] n7') [(Full 1 0); (Full 1 1)] [1].
Definition x1188' : StateX := mkStateX (at' [(0, n11')] n3') [(Full 1 0); (Full 1 1)] [1].
Definition x1189' : StateX := mkStateX (at' [(1, n11')] n8') [(Full 0 0); (Full 0 1)] [0; 1].
Definition x1190' : StateX := mkStateX (at' [(0, n5')] n7') [(Full 1 0); (Full 0 1); (Full 1 1)] [].
Definition x1191' : StateX := mkStateX (at' [(1, n11')] n5') [(Full 0 1)] [0; 1].
Definition x1192' : StateX := mkStateX (at' [(0, n5')] n6') [] [0].
Definition x1193' : StateX := mkStateX (at' [(0, n11')] n9') [(Full 1 0)] [1].
Definition x1194' : StateX := mkStateX (at' [(0, n0')] n3') [(Full 1 1)] [].
Definition x1195' : StateX := mkStateX (at' [(0, n4')] n9') [(Full 0 0); (Full 1 0)] [0].
Definition x1196' : StateX := mkStateX (fun _ : Z => n0') [(Full 0 0); (Full 1 0); (Full 1 1)] [].
Definition x1197' : StateX := mkStateX (at' [(0, n0')] n8') [(Full 0 1); (Full 1 1)] [0; 1].
Definition x1198' : StateX := mkStateX (at' [(1, n7')] n8') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [].
Definition x1199' : StateX := mkStateX (at' [(0, n1')] n6') [(Full 1 0); (Full 1 1)] [0; 1].
Definition x1200' : StateX := mkStateX (at' [(1, n3')] n8') [(Full 1 0); (Full 0 1)] [0; 1].
Definition x1201' : StateX := mkStateX (at' [(1, n4')] n5') [(Full 0 1)] [0; 1].
Definition x1202' : StateX := mkStateX (at' [(1, n1')] n6') [(Full 1 0)] [0].
Definition x1203' : StateX := mkStateX (at' [(0, n0')] n6') [(Full 0 0); (Full 1 0); (Full 0 1)] [0; 1].
Definition x1204' : StateX := mkStateX (at' [(0, n5')] n6') [(Full 1 0)] [0; 1].
Definition x1205' : StateX := mkStateX (at' [(1, n11')] n8') [(Full 0 0); (Full 1 0); (Full 1 1)] [0; 1].
Definition x1206' : StateX := mkStateX (at' [(1, n1')] n2') [(Full 0 0); (Full 1 1)] [0].
Definition x1207' : StateX := mkStateX (at' [(0, n10')] n6') [(Full 0 0); (Full 1 0)] [0].
Definition x1208' : StateX := mkStateX (at' [(1, n10')] n8') [(Full 0 0); (Full 1 0)] [0].
Definition x1209' : StateX := mkStateX (at' [(0, n0')] n4') [(Full 0 0)] [0].
Definition x1210' : StateX := mkStateX (at' [(0, n8')] n9') [(Full 1 0)] [].
Definition x1211' : StateX := mkStateX (at' [(1, n3')] n9') [(Full 1 0)] [0].
Definition x1212' : StateX := mkStateX (at' [(1, n2')] n3') [(Full 0 0)] [0].
Definition x1213' : StateX := mkStateX (at' [(1, n1')] n10') [(Full 0 0); (Full 1 0)] [0].
Definition x1214' : StateX := mkStateX (at' [(0, n6')] n7') [(Full 1 0); (Full 0 1); (Full 1 1)] [0].
Definition x1215' : StateX := mkStateX (at' [(0, n7')] n9') [(Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1216' : StateX := mkStateX (at' [(0, n6')] n9') [(Full 1 0)] [0].
Definition x1217' : StateX := mkStateX (at' [(1, n0')] n9') [] [1].
Definition x1218' : StateX := mkStateX (at' [(0, n2')] n7') [(Full 0 0); (Full 1 0); (Full 0 1)] [0].
Definition x1219' : StateX := mkStateX (at' [(1, n1')] n9') [(Full 1 0)] [1].
Definition x1220' : StateX := mkStateX (fun _ : Z => n3') [(Full 0 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1221' : StateX := mkStateX (at' [(0, n10')] n6') [(Full 0 0); (Full 0 1)] [0; 1].
Definition x1222' : StateX := mkStateX (at' [(1, n10')] n2') [(Full 1 0)] [0].
Definition x1223' : StateX := mkStateX (at' [(1, n11')] n5') [(Full 0 1); (Full 1 1)] [0; 1].
Definition x1224' : StateX := mkStateX (at' [(0, n2')] n6') [(Full 1 0)] [0; 1].
Definition x1225' : StateX := mkStateX (at' [(1, n1')] n9') [(Full 0 0)] [1].
Definition x1226' : StateX := mkStateX (at' [(0, n5')] n6') [(Full 1 0); (Full 1 1)] [1].
Definition x1227' : StateX := mkStateX (at' [(0, n1')] n6') [] [0; 1].
Definition x1228' : StateX := mkStateX (at' [(1, n3')] n5') [(Full 0 0); (Full 1 0); (Full 1 1)] [1].
Definition x1229' : StateX := mkStateX (at' [(1, n0')] n5') [(Full 0 1); (Full 1 1)] [1].
Definition x1230' : StateX := mkStateX (fun _ : Z => n3') [(Full 1 0)] [].
Definition x1231' : StateX := mkStateX (at' [(1, n1')] n10') [(Full 0 0); (Full 1 0); (Full 1 1)] [1].
Definition x1232' : StateX := mkStateX (at' [(0, n3')] n6') [(Full 1 0)] [0; 1].
Definition x1233' : StateX := mkStateX (at' [(1, n1')] n9') [(Full 0 0); (Full 1 0)] [0; 1].
Definition x1234' : StateX := mkStateX (at' [(1, n7')] n8') [(Full 0 0); (Full 1 0); (Full 0 1)] [0; 1].
Definition x1235' : StateX := mkStateX (at' [(1, n2')] n9') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1236' : StateX := mkStateX (at' [(0, n0')] n5') [(Full 0 0); (Full 1 1)] [1].
Definition x1237' : StateX := mkStateX (at' [(1, n11')] n6') [] [0; 1].
Definition x1238' : StateX := mkStateX (at' [(0, n2')] n6') [(Full 0 0); (Full 0 1)] [].
Definition x1239' : StateX := mkStateX (at' [(0, n10')] n3') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1240' : StateX := mkStateX (at' [(1, n3')] n5') [(Full 0 1); (Full 1 1)] [0].
Definition x1241' : StateX := mkStateX (at' [(0, n10')] n6') [(Full 0 0); (Full 1 0)] [0; 1].
Definition x1242' : StateX := mkStateX (at' [(1, n0')] n3') [(Full 0 0)] [0].
Definition x1243' : StateX := mkStateX (at' [(1, n11')] n4') [(Full 0 1); (Full 1 1)] [1].
Definition x1244' : StateX := mkStateX (at' [(1, n6')] n8') [(Full 0 0); (Full 1 0); (Full 0 1)] [].
Definition x1245' : StateX := mkStateX (at' [(0, n10')] n7') [(Full 0 0); (Full 0 1)] [0; 1].
Definition x1246' : StateX := mkStateX (at' [(1, n2')] n7') [(Full 0 0); (Full 1 0); (Full 0 1)] [0].
Definition x1247' : StateX := mkStateX (at' [(0, n10')] n3') [(Full 0 0); (Full 1 0); (Full 1 1)] [0; 1].
Definition x1248' : StateX := mkStateX (at' [(1, n3')] n5') [(Full 0 0); (Full 0 1)] [].
Definition x1249' : StateX := mkStateX (at' [(1, n1')] n10') [(Full 0 0); (Full 1 1)] [1].
Definition x1250' : StateX := mkStateX (at' [(1, n3')] n8') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [1].
Definition x1251' : StateX := mkStateX (at' [(0, n5')] n9') [(Full 1 0)] [1].
Definition x1252' : StateX := mkStateX (at' [(1, n7')] n8') [] [0].
Definition x1253' : StateX := mkStateX (at' [(1, n1')] n5') [(Full 1 0); (Full 0 1); (Full 1 1)] [1].
Definition x1254' : StateX := mkStateX (at' [(1, n1')] n6') [(Full 0 0); (Full 1 0); (Full 1 1)] [].
Definition x1255' : StateX := mkStateX (at' [(0, n10')] n2') [(Full 1 0)] [0; 1].
Definition x1256' : StateX := mkStateX (at' [(1, n6')] n8') [] [0; 1].
Definition x1257' : StateX := mkStateX (at' [(1, n11')] n6') [(Full 1 0); (Full 0 1)] [0; 1].
Definition x1258' : StateX := mkStateX (at' [(1, n3')] n6') [(Full 1 0)] [].
Definition x1259' : StateX := mkStateX (at' [(1, n4')] n9') [(Full 0 0); (Full 1 0)] [1].
Definition x1260' : StateX := mkStateX (at' [(0, n2')] n5') [(Full 1 0); (Full 0 1); (Full 1 1)] [1].
Definition x1261' : StateX := mkStateX (at' [(0, n10')] n7') [(Full 0 0)] [0].
Definition x1262' : StateX := mkStateX (at' [(0, n0')] n2') [(Full 1 0)] [1].
Definition x1263' : StateX := mkStateX (at' [(1, n11')] n6') [(Full 1 0)] [1].
Definition x1264' : StateX := mkStateX (at' [(0, n0')] n3') [(Full 0 1)] [].
Definition x1265' : StateX := mkStateX (at' [(1, n4')] n9') [(Full 0 0); (Full 1 0)] [0; 1].
Definition x1266' : StateX := mkStateX (at' [(1, n1')] n2') [] [0].
Definition x1267' : StateX := mkStateX (at' [(1, n11')] n5') [(Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1268' : StateX := mkStateX (fun _ : Z => n8') [(Full 0 0); (Full 1 0); (Full 0 1)] [].
Definition x1269' : StateX := mkStateX (at' [(1, n10')] n5') [(Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1270' : StateX := mkStateX (at' [(1, n3')] n8') [(Full 0 0); (Full 1 0); (Full 1 1)] [1].
Definition x1271' : StateX := mkStateX (at' [(1, n1')] n10') [(Full 0 0)] [0].
Definition x1272' : StateX := mkStateX (at' [(1, n2')] n5') [(Full 0 0); (Full 0 1); (Full 1 1)] [1].
Definition x1273' : StateX := mkStateX (at' [(0, n4')] n9') [(Full 1 0); (Full 0 1)] [1].
Definition x1274' : StateX := mkStateX (at' [(1, n6')] n8') [(Full 1 0); (Full 0 1)] [0; 1].
Definition x1275' : StateX := mkStateX (at' [(1, n11')] n5') [(Full 1 1)] [0; 1].
Definition x1276' : StateX := mkStateX (at' [(0, n0')] n5') [(Full 1 0)] [1].
Definition x1277' : StateX := mkStateX (at' [(1, n10')] n9') [] [1].
Definition x1278' : StateX := mkStateX (at' [(1, n6')] n8') [(Full 1 0)] [0].
Definition x1279' : StateX := mkStateX (at' [(0, n1')] n11') [(Full 0 0)] [1].
Definition x1280' : StateX := mkStateX (at' [(0, n5')] n6') [(Full 0 1)] [0].
Definition x1281' : StateX := mkStateX (at' [(0, n10')] n5') [(Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1282' : StateX := mkStateX (fun _ : Z => n5') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1283' : StateX := mkStateX (at' [(1, n10')] n5') [(Full 0 1)] [0; 1].
Definition x1284' : StateX := mkStateX (at' [(0, n4')] n5') [(Full 0 1)] [].
Definition x1285' : StateX := mkStateX (at' [(0, n2')] n4') [(Full 1 0); (Full 0 1); (Full 1 1)] [1].
Definition x1286' : StateX := mkStateX (at' [(1, n1')] n8') [(Full 0 1); (Full 1 1)] [].
Definition x1287' : StateX := mkStateX (at' [(1, n11')] n2') [(Full 0 1)] [0; 1].
Definition x1288' : StateX := mkStateX (at' [(0, n2')] n9') [] [].
Definition x1289' : StateX := mkStateX (at' [(0, n10')] n11') [(Full 0 0)] [0; 1].
Definition x1290' : StateX := mkStateX (at' [(1, n3')] n8') [(Full 0 0); (Full 1 1)] [0].
Definition x1291' : StateX := mkStateX (at' [(0, n0')] n6') [(Full 1 0)] [0].
Definition x1292' : StateX := mkStateX (at' [(0, n3')] n6') [(Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1293' : StateX := mkStateX (at' [(0, n0')] n4') [(Full 1 1)] [0].
Definition x1294' : StateX := mkStateX (at' [(0, n2')] n8') [(Full 0 0); (Full 1 0); (Full 1 1)] [0].
Definition x1295' : StateX := mkStateX (at' [(1, n1')] n9') [(Full 0 1); (Full 1 1)] [0; 1].
Definition x1296' : StateX := mkStateX (fun _ : Z => n6') [(Full 1 1)] [0].
Definition x1297' : StateX := mkStateX (at' [(1, n11')] n5') [(Full 0 0); (Full 0 1)] [0; 1].
Definition x1298' : StateX := mkStateX (at' [(0, n2')] n3') [(Full 1 0); (Full 1 1)] [1].
Definition x1299' : StateX := mkStateX (at' [(0, n10')] n2') [(Full 1 0); (Full 0 1); (Full 1 1)] [0].
Definition x1300' : StateX := mkStateX (at' [(1, n6')] n8') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [1].
Definition x1301' : StateX := mkStateX (at' [(1, n1')] n4') [(Full 1 0); (Full 0 1); (Full 1 1)] [1].
Definition x1302' : StateX := mkStateX (at' [(1, n1')] n8') [(Full 0 0); (Full 1 0)] [].
Definition x1303' : StateX := mkStateX (at' [(1, n3')] n7') [(Full 0 1)] [].
Definition x1304' : StateX := mkStateX (at' [(1, n6')] n8') [(Full 0 1); (Full 1 1)] [0; 1].
Definition x1305' : StateX := mkStateX (at' [(0, n3')] n6') [(Full 0 0); (Full 1 0); (Full 0 1)] [0].
Definition x1306' : StateX := mkStateX (fun _ : Z => n2') [(Full 0 0)] [1].
Definition x1307' : StateX := mkStateX (at' [(0, n2')] n6') [(Full 0 0); (Full 0 1)] [1].
Definition x1308' : StateX := mkStateX (at' [(0, n2')] n7') [] [1].
Definition x1309' : StateX := mkStateX (at' [(0, n1')] n2') [(Full 1 1)] [1].
Definition x1310' : StateX := mkStateX (at' [(1, n3')] n8') [(Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1311' : StateX := mkStateX (at' [(0, n2')] n5') [(Full 1 0); (Full 0 1)] [0; 1].
Definition x1312' : StateX := mkStateX (at' [(0, n2')] n3') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [1].
Definition x1313' : StateX := mkStateX (at' [(0, n5')] n7') [(Full 0 0); (Full 1 0); (Full 1 1)] [0; 1].
Definition x1314' : StateX := mkStateX (at' [(0, n0')] n7') [(Full 0 0); (Full 0 1); (Full 1 1)] [1].
Definition x1315' : StateX := mkStateX (at' [(0, n0')] n7') [(Full 1 0); (Full 1 1)] [1].
Definition x1316' : StateX := mkStateX (at' [(0, n3')] n7') [(Full 0 0); (Full 1 0)] [0].
Definition x1317' : StateX := mkStateX (at' [(0, n3')] n6') [(Full 0 1)] [0; 1].
Definition x1318' : StateX := mkStateX (at' [(1, n1')] n3') [(Full 0 1)] [].
Definition x1319' : StateX := mkStateX (at' [(1, n3')] n5') [(Full 0 0); (Full 0 1)] [0].
Definition x1320' : StateX := mkStateX (at' [(1, n7')] n8') [(Full 1 0)] [].
Definition x1321' : StateX := mkStateX (at' [(0, n2')] n5') [(Full 0 0); (Full 0 1)] [0].
Definition x1322' : StateX := mkStateX (at' [(1, n3')] n5') [(Full 0 0); (Full 1 1)] [0; 1].
Definition x1323' : StateX := mkStateX (at' [(1, n1')] n8') [(Full 0 1)] [0].
Definition x1324' : StateX := mkStateX (at' [(1, n2')] n5') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1325' : StateX := mkStateX (fun _ : Z => n8') [] [0].
Definition x1326' : StateX := mkStateX (at' [(1, n3')] n8') [(Full 1 0)] [0].
Definition x1327' : StateX := mkStateX (at' [(0, n2')] n5') [(Full 0 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1328' : StateX := mkStateX (at' [(0, n2')] n3') [(Full 0 1)] [0; 1].
Definition x1329' : StateX := mkStateX (fun _ : Z => n8') [(Full 0 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1330' : StateX := mkStateX (at' [(1, n1')] n6') [(Full 0 0); (Full 1 0); (Full 1 1)] [0].
Definition x1331' : StateX := mkStateX (at' [(0, n1')] n3') [(Full 1 1)] [].
Definition x1332' : StateX := mkStateX (at' [(1, n0')] n2') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [].
Definition x1333' : StateX := mkStateX (at' [(0, n2')] n3') [(Full 0 0); (Full 1 0); (Full 1 1)] [].
Definition x1334' : StateX := mkStateX (at' [(0, n2')] n3') [(Full 0 0); (Full 1 1)] [1].
Definition x1335' : StateX := mkStateX (at' [(1, n1')] n2') [(Full 0 1)] [].
Definition x1336' : StateX := mkStateX (at' [(0, n2')] n6') [(Full 1 1)] [1].
Definition x1337' : StateX := mkStateX (at' [(1, n6')] n7') [(Full 0 0); (Full 1 0)] [0].
Definition x1338' : StateX := mkStateX (at' [(0, n2')] n7') [] [0].
Definition x1339' : StateX := mkStateX (at' [(0, n4')] n7') [] [1].
Definition x1340' : StateX := mkStateX (at' [(0, n11')] n3') [(Full 0 1); (Full 1 1)] [].
Definition x1341' : StateX := mkStateX (at' [(0, n2')] n6') [(Full 1 0); (Full 0 1)] [1].
Definition x1342' : StateX := mkStateX (at' [(1, n3')] n5') [(Full 1 0); (Full 1 1)] [0; 1].
Definition x1343' : StateX := mkStateX (at' [(0, n2')] n8') [(Full 0 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1344' : StateX := mkStateX (at' [(0, n2')] n6') [(Full 0 0); (Full 0 1)] [0].
Definition x1345' : StateX := mkStateX (at' [(1, n2')] n5') [(Full 0 1)] [].
Definition x1346' : StateX := mkStateX (at' [(1, n2')] n5') [(Full 0 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1347' : StateX := mkStateX (at' [(0, n5')] n7') [(Full 1 1)] [1].
Definition x1348' : StateX := mkStateX (at' [(0, n2')] n7') [] [].
Definition x1349' : StateX := mkStateX (at' [(1, n0')] n2') [(Full 0 0); (Full 0 1)] [0].
Definition x1350' : StateX := mkStateX (at' [(1, n3')] n8') [(Full 0 1); (Full 1 1)] [1].
Definition x1351' : StateX := mkStateX (at' [(1, n3')] n4') [(Full 1 0); (Full 0 1)] [1].

(* List 1: the successors of a state under Next *)
Definition next1' : list (StateX * (StateX -> list StateX)) := [
  (x0', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x1', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x2', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x3', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x4', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x5', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x6', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x7', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x8', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x9', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x10', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x11', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x12', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s')]);
  (x13', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s')]);
  (x14', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s')]);
  (x15', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s')]);
  (x16', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x17', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s')]);
  (x18', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0])]);
  (x19', fun s' : StateX => [
    ]);
  (x20', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s')]);
  (x21', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s')]);
  (x22', fun s' : StateX => [
    ]);
  (x23', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s')]);
  (x24', fun s' : StateX => [
    ]);
  (x25', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x26', fun s' : StateX => [
    ]);
  (x27', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x28', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x29', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x30', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x31', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x32', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s')]);
  (x33', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x34', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x35', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x36', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x37', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x38', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x39', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x40', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x41', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x42', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x43', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x44', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x45', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x46', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x47', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x48', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x49', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x50', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x51', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x52', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x53', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x54', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x55', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x56', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x57', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x58', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x59', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x60', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x61', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x62', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x63', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x64', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x65', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x66', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s')]);
  (x67', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x68', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x69', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x70', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x71', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x72', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x73', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x74', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x75', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x76', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x77', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x78', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x79', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x80', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x81', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x82', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x83', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x84', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n4') (netX s') (fullX s')]);
  (x85', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s')]);
  (x86', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x87', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x88', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x89', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x90', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1])]);
  (x91', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x92', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x93', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x94', fun s' : StateX => [
    ]);
  (x95', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x96', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x97', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x98', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s')]);
  (x99', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')])].

(* List 2: the successors of a state under Next *)
Definition next2' : list (StateX * (StateX -> list StateX)) := [
  (x100', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x101', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x102', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x103', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s')]);
  (x104', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x105', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x106', fun s' : StateX => [
    ]);
  (x107', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x108', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n4') (netX s') (fullX s')]);
  (x109', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x110', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x111', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x112', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x113', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x114', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x115', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x116', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x117', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n11') (netX s') (fullX s')]);
  (x118', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x119', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x120', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x121', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x122', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x123', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x124', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x125', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1])]);
  (x126', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x127', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x128', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x129', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x130', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x131', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x132', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x133', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x134', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s')]);
  (x135', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x136', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x137', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x138', fun s' : StateX => [
    ]);
  (x139', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x140', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s')]);
  (x141', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x142', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x143', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x144', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x145', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x146', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x147', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x148', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x149', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x150', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x151', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x152', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s')]);
  (x153', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x154', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x155', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x156', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1])]);
  (x157', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s')]);
  (x158', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x159', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x160', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x161', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x162', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x163', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x164', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x165', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x166', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x167', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x168', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x169', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x170', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x171', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x172', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x173', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x174', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x175', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x176', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s')]);
  (x177', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x178', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x179', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x180', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s')]);
  (x181', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n4') (netX s') (fullX s')]);
  (x182', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x183', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x184', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n10') (netX s') (fullX s')]);
  (x185', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x186', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x187', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x188', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s')]);
  (x189', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x190', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x191', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x192', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s')]);
  (x193', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x194', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x195', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x196', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x197', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x198', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s')]);
  (x199', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')])].

(* List 3: the successors of a state under Next *)
Definition next3' : list (StateX * (StateX -> list StateX)) := [
  (x200', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x201', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x202', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x203', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x204', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x205', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x206', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1])]);
  (x207', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x208', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s')]);
  (x209', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x210', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x211', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x212', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x213', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x214', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x215', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x216', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x217', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x218', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s')]);
  (x219', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x220', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x221', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x222', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x223', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x224', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x225', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x226', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x227', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x228', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x229', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x230', fun s' : StateX => [
    ]);
  (x231', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x232', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x233', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x234', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1])]);
  (x235', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x236', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x237', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x238', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x239', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x240', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x241', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x242', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x243', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x244', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x245', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x246', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x247', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x248', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x249', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x250', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x251', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x252', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x253', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x254', fun s' : StateX => [
    ]);
  (x255', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n4') (netX s') (fullX s')]);
  (x256', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x257', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x258', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x259', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x260', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x261', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x262', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x263', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x264', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x265', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x266', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x267', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x268', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s')]);
  (x269', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x270', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x271', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s')]);
  (x272', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x273', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x274', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x275', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x276', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n10') (netX s') (fullX s')]);
  (x277', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x278', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x279', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x280', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x281', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n4') (netX s') (fullX s')]);
  (x282', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1])]);
  (x283', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x284', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x285', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x286', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0])]);
  (x287', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x288', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x289', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x290', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0])]);
  (x291', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x292', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x293', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s')]);
  (x294', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x295', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x296', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x297', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x298', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x299', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')])].

(* List 4: the successors of a state under Next *)
Definition next4' : list (StateX * (StateX -> list StateX)) := [
  (x300', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x301', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x302', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x303', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x304', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1])]);
  (x305', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x306', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n9') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n11') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x307', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x308', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x309', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x310', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x311', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x312', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x313', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x314', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x315', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x316', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x317', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x318', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1])]);
  (x319', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x320', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x321', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x322', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x323', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x324', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x325', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x326', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x327', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x328', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x329', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n11') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x330', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x331', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x332', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x333', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x334', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x335', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x336', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x337', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x338', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x339', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x340', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x341', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n4') (netX s') (fullX s')]);
  (x342', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x343', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x344', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s')]);
  (x345', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x346', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n10') (netX s') (fullX s')]);
  (x347', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x348', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x349', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x350', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x351', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x352', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x353', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s')]);
  (x354', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x355', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x356', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x357', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x358', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x359', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x360', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x361', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x362', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s')]);
  (x363', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x364', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x365', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x366', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x367', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x368', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n9') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n11') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x369', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x370', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x371', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x372', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x373', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x374', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x375', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x376', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x377', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x378', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x379', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x380', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x381', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x382', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s')]);
  (x383', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x384', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s')]);
  (x385', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x386', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x387', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x388', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x389', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x390', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x391', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x392', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1])]);
  (x393', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x394', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s')]);
  (x395', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n4') (netX s') (fullX s')]);
  (x396', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x397', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x398', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x399', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')])].

(* List 5: the successors of a state under Next *)
Definition next5' : list (StateX * (StateX -> list StateX)) := [
  (x400', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x401', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x402', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x403', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s')]);
  (x404', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x405', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x406', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1])]);
  (x407', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x408', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x409', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x410', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x411', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x412', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x413', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x414', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x415', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x416', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x417', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x418', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1])]);
  (x419', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x420', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x421', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s')]);
  (x422', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x423', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x424', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x425', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x426', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x427', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s')]);
  (x428', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x429', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x430', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x431', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x432', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x433', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x434', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x435', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x436', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x437', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n4') (netX s') (fullX s')]);
  (x438', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s')]);
  (x439', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x440', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x441', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x442', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x443', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x444', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x445', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x446', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x447', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x448', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x449', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x450', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x451', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x452', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x453', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s')]);
  (x454', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x455', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x456', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1])]);
  (x457', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x458', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1])]);
  (x459', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x460', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x461', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n10') (netX s') (fullX s')]);
  (x462', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s')]);
  (x463', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x464', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s')]);
  (x465', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x466', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x467', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x468', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x469', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x470', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s')]);
  (x471', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n10') (netX s') (fullX s')]);
  (x472', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x473', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x474', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x475', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x476', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s')]);
  (x477', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x478', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0])]);
  (x479', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x480', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s')]);
  (x481', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n9') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x482', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x483', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x484', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x485', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n4') (netX s') (fullX s')]);
  (x486', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x487', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x488', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n4') (netX s') (fullX s')]);
  (x489', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x490', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x491', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1])]);
  (x492', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x493', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s')]);
  (x494', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x495', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x496', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x497', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x498', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x499', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')])].

(* List 6: the successors of a state under Next *)
Definition next6' : list (StateX * (StateX -> list StateX)) := [
  (x500', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x501', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x502', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x503', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x504', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x505', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x506', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x507', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x508', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x509', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x510', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x511', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s')]);
  (x512', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x513', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x514', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n10') (netX s') (fullX s')]);
  (x515', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x516', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x517', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n9') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x518', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x519', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x520', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x521', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x522', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s')]);
  (x523', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x524', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s')]);
  (x525', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x526', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x527', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x528', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x529', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s')]);
  (x530', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x531', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x532', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s')]);
  (x533', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x534', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x535', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x536', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x537', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x538', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x539', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n11') (netX s') (fullX s')]);
  (x540', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x541', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x542', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x543', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n11') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x544', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x545', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x546', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x547', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x548', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x549', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x550', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x551', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x552', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x553', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x554', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x555', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x556', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x557', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x558', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x559', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x560', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x561', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1])]);
  (x562', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x563', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x564', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x565', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n9') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1])]);
  (x566', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x567', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n4') (netX s') (fullX s')]);
  (x568', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x569', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x570', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x571', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s')]);
  (x572', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x573', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x574', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s')]);
  (x575', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x576', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s')]);
  (x577', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x578', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x579', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x580', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s')]);
  (x581', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x582', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x583', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x584', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s')]);
  (x585', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x586', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x587', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x588', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x589', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x590', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x591', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x592', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x593', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x594', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x595', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x596', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x597', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s')]);
  (x598', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x599', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')])].

(* List 7: the successors of a state under Next *)
Definition next7' : list (StateX * (StateX -> list StateX)) := [
  (x600', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x601', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x602', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s')]);
  (x603', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x604', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x605', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n10') (netX s') (fullX s')]);
  (x606', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x607', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x608', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x609', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x610', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x611', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s')]);
  (x612', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x613', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x614', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1])]);
  (x615', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x616', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x617', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x618', fun s' : StateX => [
    ]);
  (x619', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x620', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1])]);
  (x621', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x622', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x623', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x624', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x625', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x626', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x627', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x628', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x629', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n4') (netX s') (fullX s')]);
  (x630', fun s' : StateX => [
    ]);
  (x631', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x632', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x633', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x634', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x635', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x636', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x637', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x638', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x639', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x640', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x641', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x642', fun s' : StateX => [
    ]);
  (x643', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n4') (netX s') (fullX s')]);
  (x644', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x645', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x646', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x647', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n4') (netX s') (fullX s')]);
  (x648', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x649', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n9') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x650', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x651', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x652', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x653', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x654', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x655', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x656', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n10') (netX s') (fullX s')]);
  (x657', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n10') (netX s') (fullX s')]);
  (x658', fun s' : StateX => [
    ]);
  (x659', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x660', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x661', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x662', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x663', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x664', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x665', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x666', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n10') (netX s') (fullX s')]);
  (x667', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x668', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x669', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n9') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n11') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x670', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x671', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s')]);
  (x672', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x673', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x674', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s')]);
  (x675', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s')]);
  (x676', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x677', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x678', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x679', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x680', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x681', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x682', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x683', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x684', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x685', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s')]);
  (x686', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x687', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n11') (netX s') (fullX s')]);
  (x688', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x689', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x690', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1])]);
  (x691', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x692', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x693', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x694', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x695', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x696', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1])]);
  (x697', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n9') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n11') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x698', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s')]);
  (x699', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')])].

(* List 8: the successors of a state under Next *)
Definition next8' : list (StateX * (StateX -> list StateX)) := [
  (x700', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x701', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x702', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x703', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s')]);
  (x704', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n4') (netX s') (fullX s')]);
  (x705', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x706', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x707', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x708', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x709', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x710', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x711', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x712', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x713', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x714', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x715', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x716', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s')]);
  (x717', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x718', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x719', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x720', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x721', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x722', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n4') (netX s') (fullX s')]);
  (x723', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x724', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s')]);
  (x725', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x726', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x727', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x728', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x729', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1])]);
  (x730', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x731', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x732', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x733', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x734', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x735', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x736', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x737', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s')]);
  (x738', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x739', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s')]);
  (x740', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x741', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s')]);
  (x742', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x743', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x744', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x745', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x746', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s')]);
  (x747', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x748', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x749', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x750', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s')]);
  (x751', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s')]);
  (x752', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s')]);
  (x753', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x754', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x755', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x756', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n4') (netX s') (fullX s')]);
  (x757', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x758', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n11') (netX s') (fullX s')]);
  (x759', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x760', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x761', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s')]);
  (x762', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x763', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1])]);
  (x764', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x765', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x766', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x767', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x768', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x769', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x770', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x771', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x772', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x773', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x774', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x775', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n11') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x776', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x777', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s')]);
  (x778', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x779', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x780', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x781', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x782', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x783', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1])]);
  (x784', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x785', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x786', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x787', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x788', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x789', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s')]);
  (x790', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s')]);
  (x791', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n10') (netX s') (fullX s')]);
  (x792', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x793', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1])]);
  (x794', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x795', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x796', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x797', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x798', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x799', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')])].

(* List 9: the successors of a state under Next *)
Definition next9' : list (StateX * (StateX -> list StateX)) := [
  (x800', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x801', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x802', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x803', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x804', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n10') (netX s') (fullX s')]);
  (x805', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x806', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s')]);
  (x807', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x808', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x809', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x810', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x811', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x812', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x813', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x814', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x815', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n10') (netX s') (fullX s')]);
  (x816', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x817', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x818', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s')]);
  (x819', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n4') (netX s') (fullX s')]);
  (x820', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x821', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x822', fun s' : StateX => [
    ]);
  (x823', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x824', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x825', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x826', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x827', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x828', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s')]);
  (x829', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n10') (netX s') (fullX s')]);
  (x830', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1])]);
  (x831', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s')]);
  (x832', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s')]);
  (x833', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x834', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x835', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x836', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x837', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x838', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x839', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x840', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x841', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s')]);
  (x842', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x843', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x844', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x845', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s')]);
  (x846', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x847', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x848', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x849', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x850', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x851', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n4') (netX s') (fullX s')]);
  (x852', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x853', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x854', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x855', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x856', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x857', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x858', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x859', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x860', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x861', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x862', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x863', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x864', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x865', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x866', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x867', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x868', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x869', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x870', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x871', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x872', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x873', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x874', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x875', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x876', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1])]);
  (x877', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x878', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n9') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n11') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x879', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x880', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x881', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x882', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x883', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x884', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x885', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x886', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x887', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x888', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x889', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s')]);
  (x890', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x891', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x892', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x893', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x894', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x895', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x896', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x897', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1])]);
  (x898', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x899', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')])].

(* List 10: the successors of a state under Next *)
Definition next10' : list (StateX * (StateX -> list StateX)) := [
  (x900', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x901', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x902', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x903', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x904', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x905', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s')]);
  (x906', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x907', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x908', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x909', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x910', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x911', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x912', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x913', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s')]);
  (x914', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x915', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x916', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x917', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x918', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1])]);
  (x919', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x920', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x921', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x922', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x923', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x924', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x925', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x926', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s')]);
  (x927', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x928', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x929', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x930', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x931', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x932', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x933', fun s' : StateX => [
    ]);
  (x934', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x935', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x936', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x937', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x938', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x939', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x940', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x941', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n10') (netX s') (fullX s')]);
  (x942', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n4') (netX s') (fullX s')]);
  (x943', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x944', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n9') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x945', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x946', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s')]);
  (x947', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x948', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x949', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x950', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x951', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x952', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x953', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n11') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x954', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1])]);
  (x955', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s')]);
  (x956', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n10') (netX s') (fullX s')]);
  (x957', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x958', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x959', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x960', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x961', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x962', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x963', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x964', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n9') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x965', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x966', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x967', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x968', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x969', fun s' : StateX => [
    ]);
  (x970', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1])]);
  (x971', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x972', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x973', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x974', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n4') (netX s') (fullX s')]);
  (x975', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x976', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x977', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n4') (netX s') (fullX s')]);
  (x978', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x979', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x980', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x981', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x982', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s')]);
  (x983', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x984', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s')]);
  (x985', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x986', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x987', fun s' : StateX => [
    ]);
  (x988', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x989', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x990', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1])]);
  (x991', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n10') (netX s') (fullX s')]);
  (x992', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s')]);
  (x993', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s')]);
  (x994', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1])]);
  (x995', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n9') (netX s') (fullX s')]);
  (x996', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x997', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1])]);
  (x998', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x999', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')])].

(* List 11: the successors of a state under Next *)
Definition next11' : list (StateX * (StateX -> list StateX)) := [
  (x1000', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x1001', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1002', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1003', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1004', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x1005', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1006', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s')]);
  (x1007', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x1008', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x1009', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x1010', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x1011', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x1012', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s')]);
  (x1013', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x1014', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x1015', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x1016', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x1017', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1018', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1019', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1020', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1021', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1022', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x1023', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1])]);
  (x1024', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x1025', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s')]);
  (x1026', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1027', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1028', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1029', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1030', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x1031', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1032', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1033', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1034', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1035', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1036', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n10') (netX s') (fullX s')]);
  (x1037', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s')]);
  (x1038', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x1039', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n9') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1040', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x1041', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0])]);
  (x1042', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x1043', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x1044', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x1045', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x1046', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x1047', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1048', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n11') (netX s') (fullX s')]);
  (x1049', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s')]);
  (x1050', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x1051', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x1052', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1053', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s')]);
  (x1054', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n4') (netX s') (fullX s')]);
  (x1055', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1056', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1057', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s')]);
  (x1058', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1059', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s')]);
  (x1060', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x1061', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1062', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1063', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s')]);
  (x1064', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n4') (netX s') (fullX s')]);
  (x1065', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x1066', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n4') (netX s') (fullX s')]);
  (x1067', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n4') (netX s') (fullX s')]);
  (x1068', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1069', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1070', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1071', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1072', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1073', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1074', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0])]);
  (x1075', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x1076', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1077', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1078', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s')]);
  (x1079', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x1080', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x1081', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1082', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x1083', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s')]);
  (x1084', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x1085', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1086', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1087', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x1088', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1089', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1090', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x1091', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n10') (netX s') (fullX s')]);
  (x1092', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x1093', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1094', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x1095', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1096', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x1097', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x1098', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x1099', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')])].

(* List 12: the successors of a state under Next *)
Definition next12' : list (StateX * (StateX -> list StateX)) := [
  (x1100', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x1101', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x1102', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1103', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x1104', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s')]);
  (x1105', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1106', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n11') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1107', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x1108', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1109', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n10') (netX s') (fullX s')]);
  (x1110', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1111', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x1112', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x1113', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x1114', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x1115', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x1116', fun s' : StateX => [
    ]);
  (x1117', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1118', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x1119', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1120', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x1121', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n11') (netX s') (fullX s')]);
  (x1122', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s')]);
  (x1123', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x1124', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n10') (netX s') (fullX s')]);
  (x1125', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1126', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s')]);
  (x1127', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n9') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n11') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1128', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1129', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s')]);
  (x1130', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1131', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x1132', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x1133', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x1134', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x1135', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x1136', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n9') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n11') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1137', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x1138', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1139', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1140', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x1141', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s')]);
  (x1142', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x1143', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x1144', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x1145', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1146', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1147', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1148', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1149', fun s' : StateX => [
    ]);
  (x1150', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n10') (netX s') (fullX s')]);
  (x1151', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1152', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1153', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x1154', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1155', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x1156', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1157', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n10') (netX s') (fullX s')]);
  (x1158', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x1159', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x1160', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1])]);
  (x1161', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1162', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s')]);
  (x1163', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x1164', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1])]);
  (x1165', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x1166', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s')]);
  (x1167', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x1168', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s')]);
  (x1169', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1170', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1171', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1172', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x1173', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1174', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1175', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x1176', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x1177', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x1178', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1179', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1180', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1181', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x1182', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x1183', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x1184', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s')]);
  (x1185', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x1186', fun s' : StateX => [
    ]);
  (x1187', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n4') (netX s') (fullX s')]);
  (x1188', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1189', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1190', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0])]);
  (x1191', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1192', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1193', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1194', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1195', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1196', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n4') (netX s') (fullX s')]);
  (x1197', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1198', fun s' : StateX => [
    ]);
  (x1199', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')])].

(* List 13: the successors of a state under Next *)
Definition next13' : list (StateX * (StateX -> list StateX)) := [
  (x1200', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1201', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x1202', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x1203', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1204', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1205', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1206', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x1207', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1208', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x1209', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x1210', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1211', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1212', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x1213', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x1214', fun s' : StateX => [
    ]);
  (x1215', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1216', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1217', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s')]);
  (x1218', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1219', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x1220', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1221', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1222', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x1223', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1224', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1225', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x1226', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x1227', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1228', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1229', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n4') (netX s') (fullX s')]);
  (x1230', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1231', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x1232', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1233', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x1234', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1235', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x1236', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1237', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1238', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1239', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1240', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1241', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1242', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s')]);
  (x1243', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1244', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1245', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1246', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x1247', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1248', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1249', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x1250', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1251', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1252', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1253', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x1254', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x1255', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x1256', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1257', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1258', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1259', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x1260', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s')]);
  (x1261', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1262', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x1263', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1264', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1265', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x1266', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x1267', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1268', fun s' : StateX => [
    ]);
  (x1269', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x1270', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1271', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x1272', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x1273', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1274', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1275', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1276', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s')]);
  (x1277', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x1278', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1279', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n9') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1280', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1281', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s')]);
  (x1282', fun s' : StateX => [
    ]);
  (x1283', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x1284', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x1285', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x1286', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x1287', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1288', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1289', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1290', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1291', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1292', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s')]);
  (x1293', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x1294', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s')]);
  (x1295', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x1296', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1])]);
  (x1297', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1298', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1299', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')])].

(* List 14: the successors of a state under Next *)
Definition next14' : list (StateX * (StateX -> list StateX)) := [
  (x1300', fun s' : StateX => [
    ]);
  (x1301', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x1302', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x1303', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1304', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1305', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1306', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1307', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1308', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1309', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x1310', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1311', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s')]);
  (x1312', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1313', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x1314', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s')]);
  (x1315', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x1316', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1317', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s')]);
  (x1318', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x1319', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1320', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1321', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x1322', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1323', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x1324', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x1325', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x1326', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1327', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s')]);
  (x1328', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1329', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1330', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x1331', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1332', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n4') (netX s') (fullX s')]);
  (x1333', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1334', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1335', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x1336', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x1337', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1338', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1339', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1340', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1341', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1342', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1343', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s')]);
  (x1344', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1345', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x1346', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x1347', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x1348', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1349', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s')]);
  (x1350', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1351', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')])].

(* List 15: the truth of the properties in a state *)
Definition truths1' : list (StateX * list bool) := [
  (x0', [true; true]);
  (x1', [true; true]);
  (x2', [true; true]);
  (x3', [true; true]);
  (x4', [true; true]);
  (x5', [true; true]);
  (x6', [true; true]);
  (x7', [true; true]);
  (x8', [true; true]);
  (x9', [true; true]);
  (x10', [true; true]);
  (x11', [true; true]);
  (x12', [true; true]);
  (x13', [true; true]);
  (x14', [true; true]);
  (x15', [true; true]);
  (x16', [true; true]);
  (x17', [true; true]);
  (x18', [true; true]);
  (x19', [true; true]);
  (x20', [true; true]);
  (x21', [true; true]);
  (x22', [true; true]);
  (x23', [true; true]);
  (x24', [true; true]);
  (x25', [true; true]);
  (x26', [true; true]);
  (x27', [true; true]);
  (x28', [true; true]);
  (x29', [true; true]);
  (x30', [true; true]);
  (x31', [true; true]);
  (x32', [true; true]);
  (x33', [true; true]);
  (x34', [true; true]);
  (x35', [true; true]);
  (x36', [true; true]);
  (x37', [true; true]);
  (x38', [true; true]);
  (x39', [true; true]);
  (x40', [true; true]);
  (x41', [true; true]);
  (x42', [true; true]);
  (x43', [true; true]);
  (x44', [true; true]);
  (x45', [true; true]);
  (x46', [true; true]);
  (x47', [true; true]);
  (x48', [true; true]);
  (x49', [true; true]);
  (x50', [true; true]);
  (x51', [true; true]);
  (x52', [true; true]);
  (x53', [true; true]);
  (x54', [true; true]);
  (x55', [true; true]);
  (x56', [true; true]);
  (x57', [true; true]);
  (x58', [true; true]);
  (x59', [true; true]);
  (x60', [true; true]);
  (x61', [true; true]);
  (x62', [true; true]);
  (x63', [true; true]);
  (x64', [true; true]);
  (x65', [true; true]);
  (x66', [true; true]);
  (x67', [true; true]);
  (x68', [true; true]);
  (x69', [true; true]);
  (x70', [true; true]);
  (x71', [true; true]);
  (x72', [true; true]);
  (x73', [true; true]);
  (x74', [true; true]);
  (x75', [true; true]);
  (x76', [true; true]);
  (x77', [true; true]);
  (x78', [true; true]);
  (x79', [true; true]);
  (x80', [true; true]);
  (x81', [true; true]);
  (x82', [true; true]);
  (x83', [false; false]);
  (x84', [false; true]);
  (x85', [true; false]);
  (x86', [true; true]);
  (x87', [false; false]);
  (x88', [false; true]);
  (x89', [true; false]);
  (x90', [true; true]);
  (x91', [false; false]);
  (x92', [false; true]);
  (x93', [true; false]);
  (x94', [true; true]);
  (x95', [false; false]);
  (x96', [false; true]);
  (x97', [true; false]);
  (x98', [true; true]);
  (x99', [false; false])].

(* List 16: the truth of the properties in a state *)
Definition truths2' : list (StateX * list bool) := [
  (x100', [false; true]);
  (x101', [true; false]);
  (x102', [true; true]);
  (x103', [false; false]);
  (x104', [false; true]);
  (x105', [true; false]);
  (x106', [true; true]);
  (x107', [false; false]);
  (x108', [false; true]);
  (x109', [true; false]);
  (x110', [true; true]);
  (x111', [false; false]);
  (x112', [false; true]);
  (x113', [true; false]);
  (x114', [true; true]);
  (x115', [false; false]);
  (x116', [false; true]);
  (x117', [true; false]);
  (x118', [true; true]);
  (x119', [false; false]);
  (x120', [false; true]);
  (x121', [true; false]);
  (x122', [true; true]);
  (x123', [false; false]);
  (x124', [false; true]);
  (x125', [true; false]);
  (x126', [true; true]);
  (x127', [false; false]);
  (x128', [false; true]);
  (x129', [true; false]);
  (x130', [true; true]);
  (x131', [false; false]);
  (x132', [false; true]);
  (x133', [true; false]);
  (x134', [true; true]);
  (x135', [false; false]);
  (x136', [false; true]);
  (x137', [true; false]);
  (x138', [true; true]);
  (x139', [false; false]);
  (x140', [false; true]);
  (x141', [true; false]);
  (x142', [true; true]);
  (x143', [false; false]);
  (x144', [false; true]);
  (x145', [true; false]);
  (x146', [true; true]);
  (x147', [false; false]);
  (x148', [false; true]);
  (x149', [true; false]);
  (x150', [true; true]);
  (x151', [false; false]);
  (x152', [false; true]);
  (x153', [true; false]);
  (x154', [true; true]);
  (x155', [false; false]);
  (x156', [false; true]);
  (x157', [true; false]);
  (x158', [true; true]);
  (x159', [false; false]);
  (x160', [false; true]);
  (x161', [true; false]);
  (x162', [true; true]);
  (x163', [false; false]);
  (x164', [false; true]);
  (x165', [true; false]);
  (x166', [true; true]);
  (x167', [false; false]);
  (x168', [false; true]);
  (x169', [true; false]);
  (x170', [true; true]);
  (x171', [false; false]);
  (x172', [false; true]);
  (x173', [true; false]);
  (x174', [true; true]);
  (x175', [false; false]);
  (x176', [false; true]);
  (x177', [true; false]);
  (x178', [true; true]);
  (x179', [false; false]);
  (x180', [false; true]);
  (x181', [true; false]);
  (x182', [true; true]);
  (x183', [false; false]);
  (x184', [false; true]);
  (x185', [true; false]);
  (x186', [true; true]);
  (x187', [false; false]);
  (x188', [false; true]);
  (x189', [true; false]);
  (x190', [true; true]);
  (x191', [false; false]);
  (x192', [false; true]);
  (x193', [true; false]);
  (x194', [true; true]);
  (x195', [false; false]);
  (x196', [false; true]);
  (x197', [true; false]);
  (x198', [true; true]);
  (x199', [false; false])].

(* List 17: the truth of the properties in a state *)
Definition truths3' : list (StateX * list bool) := [
  (x200', [false; true]);
  (x201', [true; false]);
  (x202', [true; true]);
  (x203', [false; false]);
  (x204', [false; true]);
  (x205', [true; false]);
  (x206', [true; true]);
  (x207', [false; false]);
  (x208', [false; true]);
  (x209', [true; false]);
  (x210', [true; true]);
  (x211', [false; false]);
  (x212', [false; true]);
  (x213', [true; false]);
  (x214', [true; true]);
  (x215', [false; false]);
  (x216', [false; true]);
  (x217', [true; false]);
  (x218', [true; true]);
  (x219', [false; false]);
  (x220', [false; true]);
  (x221', [true; false]);
  (x222', [true; true]);
  (x223', [false; false]);
  (x224', [false; true]);
  (x225', [true; false]);
  (x226', [true; true]);
  (x227', [false; false]);
  (x228', [false; true]);
  (x229', [true; false]);
  (x230', [true; true]);
  (x231', [false; false]);
  (x232', [false; true]);
  (x233', [true; false]);
  (x234', [true; true]);
  (x235', [false; false]);
  (x236', [false; true]);
  (x237', [true; false]);
  (x238', [true; true]);
  (x239', [false; false]);
  (x240', [false; true]);
  (x241', [true; false]);
  (x242', [true; true]);
  (x243', [false; false]);
  (x244', [false; true]);
  (x245', [true; false]);
  (x246', [true; true]);
  (x247', [false; false]);
  (x248', [false; true]);
  (x249', [true; false]);
  (x250', [true; true]);
  (x251', [false; false]);
  (x252', [false; true]);
  (x253', [true; false]);
  (x254', [true; true]);
  (x255', [false; false]);
  (x256', [false; true]);
  (x257', [true; false]);
  (x258', [true; true]);
  (x259', [false; false]);
  (x260', [false; true]);
  (x261', [true; false]);
  (x262', [true; true]);
  (x263', [false; false]);
  (x264', [false; true]);
  (x265', [true; false]);
  (x266', [true; true]);
  (x267', [false; false]);
  (x268', [false; true]);
  (x269', [true; false]);
  (x270', [true; true]);
  (x271', [false; false]);
  (x272', [false; true]);
  (x273', [true; false]);
  (x274', [true; true]);
  (x275', [false; false]);
  (x276', [false; true]);
  (x277', [true; false]);
  (x278', [true; true]);
  (x279', [false; false]);
  (x280', [false; true]);
  (x281', [true; false]);
  (x282', [true; true]);
  (x283', [false; false]);
  (x284', [false; true]);
  (x285', [true; false]);
  (x286', [true; true]);
  (x287', [false; false]);
  (x288', [false; true]);
  (x289', [true; false]);
  (x290', [true; true]);
  (x291', [false; false]);
  (x292', [false; true]);
  (x293', [true; false]);
  (x294', [true; true]);
  (x295', [false; false]);
  (x296', [false; true]);
  (x297', [true; false]);
  (x298', [true; true]);
  (x299', [false; false])].

(* List 18: the truth of the properties in a state *)
Definition truths4' : list (StateX * list bool) := [
  (x300', [false; true]);
  (x301', [true; false]);
  (x302', [true; true]);
  (x303', [false; false]);
  (x304', [false; true]);
  (x305', [true; false]);
  (x306', [true; true]);
  (x307', [false; false]);
  (x308', [false; true]);
  (x309', [true; false]);
  (x310', [true; true]);
  (x311', [false; false]);
  (x312', [false; true]);
  (x313', [true; false]);
  (x314', [true; true]);
  (x315', [false; false]);
  (x316', [false; true]);
  (x317', [true; false]);
  (x318', [true; true]);
  (x319', [false; false]);
  (x320', [false; true]);
  (x321', [true; false]);
  (x322', [true; true]);
  (x323', [false; false]);
  (x324', [false; true]);
  (x325', [true; false]);
  (x326', [true; true]);
  (x327', [false; false]);
  (x328', [false; true]);
  (x329', [true; false]);
  (x330', [true; true]);
  (x331', [false; false]);
  (x332', [false; true]);
  (x333', [true; false]);
  (x334', [true; true]);
  (x335', [false; false]);
  (x336', [false; true]);
  (x337', [true; false]);
  (x338', [true; true]);
  (x339', [false; false]);
  (x340', [false; true]);
  (x341', [true; false]);
  (x342', [true; true]);
  (x343', [false; false]);
  (x344', [false; true]);
  (x345', [true; false]);
  (x346', [true; true]);
  (x347', [false; false]);
  (x348', [false; true]);
  (x349', [true; false]);
  (x350', [true; true]);
  (x351', [false; false]);
  (x352', [false; true]);
  (x353', [true; false]);
  (x354', [true; true]);
  (x355', [false; false]);
  (x356', [false; true]);
  (x357', [true; false]);
  (x358', [true; true]);
  (x359', [false; false]);
  (x360', [false; true]);
  (x361', [true; false]);
  (x362', [true; true]);
  (x363', [false; false]);
  (x364', [false; true]);
  (x365', [true; false]);
  (x366', [true; true]);
  (x367', [false; false]);
  (x368', [false; true]);
  (x369', [true; false]);
  (x370', [true; true]);
  (x371', [false; false]);
  (x372', [false; true]);
  (x373', [true; false]);
  (x374', [true; true]);
  (x375', [false; false]);
  (x376', [false; true]);
  (x377', [true; false]);
  (x378', [true; true]);
  (x379', [false; false]);
  (x380', [false; true]);
  (x381', [true; false]);
  (x382', [true; true]);
  (x383', [false; false]);
  (x384', [false; true]);
  (x385', [true; false]);
  (x386', [true; true]);
  (x387', [false; false]);
  (x388', [false; true]);
  (x389', [true; false]);
  (x390', [true; true]);
  (x391', [false; false]);
  (x392', [false; true]);
  (x393', [true; false]);
  (x394', [true; true]);
  (x395', [false; false]);
  (x396', [false; true]);
  (x397', [true; false]);
  (x398', [true; true]);
  (x399', [false; false])].

(* List 19: the truth of the properties in a state *)
Definition truths5' : list (StateX * list bool) := [
  (x400', [false; true]);
  (x401', [true; false]);
  (x402', [true; true]);
  (x403', [false; false]);
  (x404', [false; true]);
  (x405', [true; false]);
  (x406', [true; true]);
  (x407', [false; false]);
  (x408', [false; true]);
  (x409', [true; false]);
  (x410', [true; true]);
  (x411', [false; false]);
  (x412', [false; true]);
  (x413', [true; false]);
  (x414', [true; true]);
  (x415', [false; false]);
  (x416', [false; true]);
  (x417', [true; false]);
  (x418', [true; true]);
  (x419', [false; false]);
  (x420', [false; true]);
  (x421', [true; false]);
  (x422', [true; true]);
  (x423', [false; false]);
  (x424', [false; true]);
  (x425', [true; false]);
  (x426', [true; true]);
  (x427', [false; false]);
  (x428', [false; true]);
  (x429', [true; false]);
  (x430', [true; true]);
  (x431', [false; false]);
  (x432', [false; true]);
  (x433', [true; false]);
  (x434', [true; true]);
  (x435', [false; false]);
  (x436', [false; true]);
  (x437', [true; false]);
  (x438', [true; true]);
  (x439', [false; false]);
  (x440', [false; true]);
  (x441', [true; false]);
  (x442', [true; true]);
  (x443', [false; false]);
  (x444', [false; true]);
  (x445', [true; false]);
  (x446', [true; true]);
  (x447', [false; false]);
  (x448', [false; true]);
  (x449', [true; false]);
  (x450', [true; true]);
  (x451', [false; false]);
  (x452', [false; true]);
  (x453', [true; false]);
  (x454', [true; true]);
  (x455', [false; false]);
  (x456', [false; true]);
  (x457', [true; false]);
  (x458', [true; true]);
  (x459', [false; false]);
  (x460', [false; true]);
  (x461', [true; false]);
  (x462', [true; true]);
  (x463', [false; false]);
  (x464', [false; true]);
  (x465', [true; false]);
  (x466', [true; true]);
  (x467', [false; false]);
  (x468', [false; true]);
  (x469', [true; false]);
  (x470', [true; true]);
  (x471', [false; false]);
  (x472', [false; true]);
  (x473', [true; false]);
  (x474', [true; true]);
  (x475', [false; false]);
  (x476', [false; true]);
  (x477', [true; false]);
  (x478', [true; true]);
  (x479', [false; false]);
  (x480', [false; true]);
  (x481', [true; false]);
  (x482', [true; true]);
  (x483', [false; false]);
  (x484', [false; true]);
  (x485', [true; false]);
  (x486', [true; true]);
  (x487', [false; false]);
  (x488', [false; true]);
  (x489', [true; false]);
  (x490', [true; true]);
  (x491', [false; false]);
  (x492', [false; true]);
  (x493', [true; false]);
  (x494', [true; true]);
  (x495', [false; false]);
  (x496', [false; true]);
  (x497', [true; false]);
  (x498', [true; true]);
  (x499', [false; false])].

(* List 20: the truth of the properties in a state *)
Definition truths6' : list (StateX * list bool) := [
  (x500', [false; true]);
  (x501', [true; false]);
  (x502', [true; true]);
  (x503', [false; false]);
  (x504', [false; true]);
  (x505', [true; false]);
  (x506', [true; true]);
  (x507', [false; false]);
  (x508', [false; true]);
  (x509', [true; false]);
  (x510', [true; true]);
  (x511', [false; false]);
  (x512', [false; true]);
  (x513', [true; false]);
  (x514', [true; true]);
  (x515', [false; false]);
  (x516', [false; true]);
  (x517', [true; false]);
  (x518', [true; true]);
  (x519', [false; false]);
  (x520', [false; true]);
  (x521', [true; false]);
  (x522', [true; true]);
  (x523', [false; false]);
  (x524', [false; true]);
  (x525', [true; false]);
  (x526', [true; true]);
  (x527', [false; false]);
  (x528', [false; true]);
  (x529', [true; false]);
  (x530', [true; true]);
  (x531', [false; false]);
  (x532', [false; true]);
  (x533', [true; false]);
  (x534', [true; true]);
  (x535', [false; false]);
  (x536', [false; true]);
  (x537', [true; false]);
  (x538', [true; true]);
  (x539', [false; false]);
  (x540', [false; true]);
  (x541', [true; false]);
  (x542', [true; true]);
  (x543', [false; false]);
  (x544', [false; true]);
  (x545', [true; false]);
  (x546', [true; true]);
  (x547', [false; false]);
  (x548', [false; true]);
  (x549', [true; false]);
  (x550', [true; true]);
  (x551', [false; false]);
  (x552', [false; true]);
  (x553', [true; false]);
  (x554', [true; true]);
  (x555', [false; false]);
  (x556', [false; true]);
  (x557', [true; false]);
  (x558', [true; true]);
  (x559', [false; false]);
  (x560', [false; true]);
  (x561', [true; false]);
  (x562', [true; true]);
  (x563', [false; false]);
  (x564', [false; true]);
  (x565', [true; false]);
  (x566', [true; true]);
  (x567', [false; false]);
  (x568', [false; true]);
  (x569', [true; false]);
  (x570', [true; true]);
  (x571', [false; false]);
  (x572', [false; true]);
  (x573', [true; false]);
  (x574', [true; true]);
  (x575', [false; false]);
  (x576', [false; true]);
  (x577', [true; false]);
  (x578', [true; true]);
  (x579', [false; false]);
  (x580', [false; true]);
  (x581', [true; false]);
  (x582', [true; true]);
  (x583', [false; false]);
  (x584', [false; true]);
  (x585', [true; false]);
  (x586', [true; true]);
  (x587', [false; false]);
  (x588', [false; true]);
  (x589', [true; false]);
  (x590', [true; true]);
  (x591', [false; false]);
  (x592', [false; true]);
  (x593', [true; false]);
  (x594', [true; true]);
  (x595', [false; false]);
  (x596', [false; true]);
  (x597', [true; false]);
  (x598', [true; true]);
  (x599', [false; false])].

(* List 21: the truth of the properties in a state *)
Definition truths7' : list (StateX * list bool) := [
  (x600', [false; true]);
  (x601', [true; false]);
  (x602', [true; true]);
  (x603', [false; false]);
  (x604', [false; true]);
  (x605', [true; false]);
  (x606', [true; true]);
  (x607', [false; false]);
  (x608', [false; true]);
  (x609', [true; false]);
  (x610', [true; true]);
  (x611', [false; false]);
  (x612', [false; true]);
  (x613', [true; false]);
  (x614', [true; true]);
  (x615', [false; false]);
  (x616', [false; true]);
  (x617', [true; false]);
  (x618', [true; true]);
  (x619', [false; false]);
  (x620', [false; true]);
  (x621', [true; false]);
  (x622', [true; true]);
  (x623', [false; false]);
  (x624', [false; true]);
  (x625', [true; false]);
  (x626', [true; true]);
  (x627', [false; false]);
  (x628', [false; true]);
  (x629', [true; false]);
  (x630', [true; true]);
  (x631', [false; false]);
  (x632', [false; true]);
  (x633', [true; false]);
  (x634', [true; true]);
  (x635', [false; false]);
  (x636', [false; true]);
  (x637', [true; false]);
  (x638', [true; true]);
  (x639', [false; false]);
  (x640', [false; true]);
  (x641', [true; false]);
  (x642', [true; true]);
  (x643', [false; false]);
  (x644', [false; true]);
  (x645', [true; false]);
  (x646', [true; true]);
  (x647', [false; false]);
  (x648', [false; true]);
  (x649', [true; false]);
  (x650', [true; true]);
  (x651', [false; false]);
  (x652', [false; true]);
  (x653', [true; false]);
  (x654', [true; true]);
  (x655', [false; false]);
  (x656', [false; true]);
  (x657', [true; false]);
  (x658', [true; true]);
  (x659', [false; false]);
  (x660', [false; true]);
  (x661', [true; false]);
  (x662', [true; true]);
  (x663', [false; false]);
  (x664', [false; true]);
  (x665', [true; false]);
  (x666', [true; true]);
  (x667', [false; false]);
  (x668', [false; true]);
  (x669', [true; false]);
  (x670', [true; true]);
  (x671', [false; false]);
  (x672', [false; true]);
  (x673', [true; false]);
  (x674', [true; true]);
  (x675', [false; false]);
  (x676', [false; true]);
  (x677', [true; false]);
  (x678', [true; true]);
  (x679', [false; false]);
  (x680', [false; true]);
  (x681', [true; false]);
  (x682', [true; true]);
  (x683', [false; false]);
  (x684', [false; true]);
  (x685', [true; false]);
  (x686', [true; true]);
  (x687', [false; false]);
  (x688', [false; true]);
  (x689', [true; false]);
  (x690', [true; true]);
  (x691', [false; false]);
  (x692', [false; true]);
  (x693', [true; false]);
  (x694', [true; true]);
  (x695', [false; false]);
  (x696', [false; true]);
  (x697', [true; false]);
  (x698', [true; true]);
  (x699', [false; false])].

(* List 22: the truth of the properties in a state *)
Definition truths8' : list (StateX * list bool) := [
  (x700', [false; true]);
  (x701', [true; false]);
  (x702', [true; true]);
  (x703', [false; false]);
  (x704', [false; true]);
  (x705', [true; false]);
  (x706', [true; true]);
  (x707', [false; false]);
  (x708', [false; true]);
  (x709', [true; false]);
  (x710', [true; true]);
  (x711', [false; false]);
  (x712', [false; true]);
  (x713', [true; false]);
  (x714', [true; true]);
  (x715', [false; false]);
  (x716', [false; true]);
  (x717', [true; false]);
  (x718', [true; true]);
  (x719', [false; false]);
  (x720', [false; true]);
  (x721', [true; false]);
  (x722', [true; true]);
  (x723', [false; false]);
  (x724', [false; true]);
  (x725', [true; false]);
  (x726', [true; true]);
  (x727', [false; false]);
  (x728', [false; true]);
  (x729', [true; false]);
  (x730', [true; true]);
  (x731', [false; false]);
  (x732', [false; true]);
  (x733', [true; false]);
  (x734', [true; true]);
  (x735', [false; false]);
  (x736', [false; true]);
  (x737', [true; false]);
  (x738', [true; true]);
  (x739', [false; false]);
  (x740', [false; true]);
  (x741', [true; false]);
  (x742', [true; true]);
  (x743', [false; false]);
  (x744', [false; true]);
  (x745', [true; false]);
  (x746', [true; true]);
  (x747', [false; false]);
  (x748', [false; true]);
  (x749', [true; false]);
  (x750', [true; true]);
  (x751', [false; false]);
  (x752', [false; true]);
  (x753', [true; false]);
  (x754', [true; true]);
  (x755', [false; false]);
  (x756', [false; true]);
  (x757', [true; false]);
  (x758', [true; true]);
  (x759', [false; false]);
  (x760', [false; true]);
  (x761', [true; false]);
  (x762', [true; true]);
  (x763', [false; false]);
  (x764', [false; true]);
  (x765', [true; false]);
  (x766', [true; true]);
  (x767', [false; false]);
  (x768', [false; true]);
  (x769', [true; false]);
  (x770', [true; true]);
  (x771', [false; false]);
  (x772', [false; true]);
  (x773', [true; false]);
  (x774', [true; true]);
  (x775', [false; false]);
  (x776', [false; true]);
  (x777', [true; false]);
  (x778', [true; true]);
  (x779', [false; false]);
  (x780', [false; true]);
  (x781', [true; false]);
  (x782', [true; true]);
  (x783', [false; false]);
  (x784', [false; true]);
  (x785', [true; false]);
  (x786', [true; true]);
  (x787', [false; false]);
  (x788', [false; true]);
  (x789', [true; false]);
  (x790', [true; true]);
  (x791', [false; false]);
  (x792', [false; true]);
  (x793', [true; false]);
  (x794', [true; true]);
  (x795', [false; false]);
  (x796', [false; true]);
  (x797', [true; false]);
  (x798', [true; true]);
  (x799', [false; false])].

(* List 23: the truth of the properties in a state *)
Definition truths9' : list (StateX * list bool) := [
  (x800', [false; true]);
  (x801', [true; false]);
  (x802', [true; true]);
  (x803', [false; false]);
  (x804', [false; true]);
  (x805', [true; false]);
  (x806', [true; true]);
  (x807', [false; false]);
  (x808', [false; true]);
  (x809', [true; false]);
  (x810', [true; true]);
  (x811', [false; false]);
  (x812', [false; true]);
  (x813', [true; false]);
  (x814', [true; true]);
  (x815', [false; false]);
  (x816', [false; true]);
  (x817', [true; false]);
  (x818', [true; true]);
  (x819', [false; false]);
  (x820', [false; true]);
  (x821', [true; false]);
  (x822', [true; true]);
  (x823', [false; false]);
  (x824', [false; true]);
  (x825', [true; false]);
  (x826', [true; true]);
  (x827', [false; false]);
  (x828', [false; true]);
  (x829', [true; false]);
  (x830', [true; true]);
  (x831', [false; false]);
  (x832', [false; true]);
  (x833', [true; false]);
  (x834', [true; true]);
  (x835', [false; false]);
  (x836', [false; true]);
  (x837', [true; false]);
  (x838', [true; true]);
  (x839', [false; false]);
  (x840', [false; true]);
  (x841', [true; false]);
  (x842', [true; true]);
  (x843', [false; false]);
  (x844', [false; true]);
  (x845', [true; false]);
  (x846', [true; true]);
  (x847', [false; false]);
  (x848', [false; true]);
  (x849', [true; false]);
  (x850', [true; true]);
  (x851', [false; false]);
  (x852', [false; true]);
  (x853', [true; false]);
  (x854', [true; true]);
  (x855', [false; false]);
  (x856', [false; true]);
  (x857', [true; false]);
  (x858', [true; true]);
  (x859', [false; false]);
  (x860', [false; true]);
  (x861', [true; false]);
  (x862', [true; true]);
  (x863', [false; false]);
  (x864', [false; true]);
  (x865', [true; false]);
  (x866', [true; true]);
  (x867', [false; false]);
  (x868', [false; true]);
  (x869', [true; false]);
  (x870', [true; true]);
  (x871', [false; false]);
  (x872', [true; false]);
  (x873', [true; true]);
  (x874', [false; false]);
  (x875', [true; false]);
  (x876', [true; true]);
  (x877', [false; false]);
  (x878', [true; false]);
  (x879', [true; true]);
  (x880', [false; false]);
  (x881', [true; false]);
  (x882', [true; true]);
  (x883', [false; false]);
  (x884', [true; false]);
  (x885', [true; true]);
  (x886', [false; false]);
  (x887', [true; false]);
  (x888', [true; true]);
  (x889', [false; false]);
  (x890', [true; false]);
  (x891', [true; true]);
  (x892', [false; false]);
  (x893', [true; false]);
  (x894', [true; true]);
  (x895', [false; false]);
  (x896', [true; false]);
  (x897', [true; true]);
  (x898', [false; false]);
  (x899', [true; false])].

(* List 24: the truth of the properties in a state *)
Definition truths10' : list (StateX * list bool) := [
  (x900', [true; true]);
  (x901', [false; false]);
  (x902', [true; false]);
  (x903', [true; true]);
  (x904', [false; false]);
  (x905', [true; false]);
  (x906', [true; true]);
  (x907', [false; false]);
  (x908', [true; false]);
  (x909', [true; true]);
  (x910', [false; false]);
  (x911', [true; false]);
  (x912', [true; true]);
  (x913', [false; false]);
  (x914', [true; false]);
  (x915', [true; true]);
  (x916', [false; false]);
  (x917', [true; false]);
  (x918', [true; true]);
  (x919', [false; false]);
  (x920', [true; false]);
  (x921', [true; true]);
  (x922', [false; false]);
  (x923', [true; false]);
  (x924', [true; true]);
  (x925', [false; false]);
  (x926', [true; false]);
  (x927', [true; true]);
  (x928', [false; false]);
  (x929', [true; false]);
  (x930', [true; true]);
  (x931', [false; false]);
  (x932', [true; false]);
  (x933', [true; true]);
  (x934', [false; false]);
  (x935', [true; false]);
  (x936', [true; true]);
  (x937', [false; false]);
  (x938', [true; false]);
  (x939', [true; true]);
  (x940', [false; false]);
  (x941', [true; false]);
  (x942', [true; true]);
  (x943', [false; false]);
  (x944', [true; false]);
  (x945', [true; true]);
  (x946', [false; false]);
  (x947', [true; false]);
  (x948', [true; true]);
  (x949', [false; false]);
  (x950', [true; false]);
  (x951', [true; true]);
  (x952', [false; false]);
  (x953', [true; false]);
  (x954', [true; true]);
  (x955', [false; false]);
  (x956', [true; false]);
  (x957', [true; true]);
  (x958', [false; false]);
  (x959', [true; false]);
  (x960', [true; true]);
  (x961', [false; false]);
  (x962', [true; false]);
  (x963', [true; true]);
  (x964', [false; false]);
  (x965', [true; false]);
  (x966', [true; true]);
  (x967', [false; false]);
  (x968', [true; false]);
  (x969', [true; true]);
  (x970', [false; false]);
  (x971', [true; false]);
  (x972', [true; true]);
  (x973', [false; false]);
  (x974', [true; false]);
  (x975', [true; true]);
  (x976', [false; false]);
  (x977', [true; false]);
  (x978', [true; true]);
  (x979', [false; false]);
  (x980', [true; false]);
  (x981', [true; true]);
  (x982', [false; false]);
  (x983', [true; false]);
  (x984', [true; true]);
  (x985', [false; false]);
  (x986', [true; false]);
  (x987', [true; true]);
  (x988', [false; false]);
  (x989', [true; false]);
  (x990', [true; true]);
  (x991', [false; false]);
  (x992', [true; false]);
  (x993', [true; true]);
  (x994', [false; false]);
  (x995', [true; false]);
  (x996', [true; true]);
  (x997', [false; false]);
  (x998', [true; false]);
  (x999', [true; true])].

(* List 25: the truth of the properties in a state *)
Definition truths11' : list (StateX * list bool) := [
  (x1000', [false; false]);
  (x1001', [true; false]);
  (x1002', [true; true]);
  (x1003', [false; false]);
  (x1004', [true; false]);
  (x1005', [true; true]);
  (x1006', [false; false]);
  (x1007', [true; false]);
  (x1008', [true; true]);
  (x1009', [false; false]);
  (x1010', [true; false]);
  (x1011', [true; true]);
  (x1012', [false; false]);
  (x1013', [true; false]);
  (x1014', [true; true]);
  (x1015', [false; false]);
  (x1016', [true; false]);
  (x1017', [true; true]);
  (x1018', [false; false]);
  (x1019', [true; false]);
  (x1020', [true; true]);
  (x1021', [false; false]);
  (x1022', [true; false]);
  (x1023', [true; true]);
  (x1024', [false; false]);
  (x1025', [true; false]);
  (x1026', [true; true]);
  (x1027', [false; false]);
  (x1028', [true; false]);
  (x1029', [true; true]);
  (x1030', [false; false]);
  (x1031', [true; false]);
  (x1032', [true; true]);
  (x1033', [false; false]);
  (x1034', [true; false]);
  (x1035', [true; true]);
  (x1036', [false; false]);
  (x1037', [true; false]);
  (x1038', [true; true]);
  (x1039', [false; false]);
  (x1040', [true; false]);
  (x1041', [true; true]);
  (x1042', [false; false]);
  (x1043', [true; false]);
  (x1044', [true; true]);
  (x1045', [false; false]);
  (x1046', [true; false]);
  (x1047', [true; true]);
  (x1048', [false; false]);
  (x1049', [true; false]);
  (x1050', [true; true]);
  (x1051', [false; false]);
  (x1052', [true; false]);
  (x1053', [true; true]);
  (x1054', [false; false]);
  (x1055', [true; false]);
  (x1056', [true; true]);
  (x1057', [false; false]);
  (x1058', [true; false]);
  (x1059', [true; true]);
  (x1060', [false; false]);
  (x1061', [true; false]);
  (x1062', [true; true]);
  (x1063', [false; false]);
  (x1064', [true; false]);
  (x1065', [true; true]);
  (x1066', [false; false]);
  (x1067', [true; false]);
  (x1068', [true; true]);
  (x1069', [false; false]);
  (x1070', [true; false]);
  (x1071', [true; true]);
  (x1072', [false; false]);
  (x1073', [true; false]);
  (x1074', [true; true]);
  (x1075', [false; false]);
  (x1076', [true; false]);
  (x1077', [true; true]);
  (x1078', [false; false]);
  (x1079', [true; false]);
  (x1080', [true; true]);
  (x1081', [false; false]);
  (x1082', [true; false]);
  (x1083', [true; true]);
  (x1084', [false; false]);
  (x1085', [true; false]);
  (x1086', [true; true]);
  (x1087', [false; false]);
  (x1088', [true; false]);
  (x1089', [true; true]);
  (x1090', [false; false]);
  (x1091', [true; false]);
  (x1092', [true; true]);
  (x1093', [false; false]);
  (x1094', [true; false]);
  (x1095', [true; true]);
  (x1096', [false; false]);
  (x1097', [true; false]);
  (x1098', [true; true]);
  (x1099', [false; false])].

(* List 26: the truth of the properties in a state *)
Definition truths12' : list (StateX * list bool) := [
  (x1100', [true; false]);
  (x1101', [true; true]);
  (x1102', [false; false]);
  (x1103', [true; false]);
  (x1104', [true; true]);
  (x1105', [false; false]);
  (x1106', [true; false]);
  (x1107', [true; true]);
  (x1108', [false; false]);
  (x1109', [true; false]);
  (x1110', [true; true]);
  (x1111', [false; false]);
  (x1112', [true; false]);
  (x1113', [true; true]);
  (x1114', [false; false]);
  (x1115', [true; false]);
  (x1116', [true; true]);
  (x1117', [false; false]);
  (x1118', [true; false]);
  (x1119', [true; true]);
  (x1120', [false; false]);
  (x1121', [true; false]);
  (x1122', [true; true]);
  (x1123', [false; false]);
  (x1124', [true; false]);
  (x1125', [true; true]);
  (x1126', [false; false]);
  (x1127', [true; false]);
  (x1128', [true; true]);
  (x1129', [false; false]);
  (x1130', [true; false]);
  (x1131', [true; true]);
  (x1132', [false; false]);
  (x1133', [true; false]);
  (x1134', [true; true]);
  (x1135', [false; false]);
  (x1136', [true; false]);
  (x1137', [true; true]);
  (x1138', [false; false]);
  (x1139', [true; false]);
  (x1140', [true; true]);
  (x1141', [false; false]);
  (x1142', [true; false]);
  (x1143', [true; true]);
  (x1144', [false; false]);
  (x1145', [true; false]);
  (x1146', [true; true]);
  (x1147', [false; false]);
  (x1148', [true; false]);
  (x1149', [true; true]);
  (x1150', [false; false]);
  (x1151', [true; false]);
  (x1152', [true; true]);
  (x1153', [false; false]);
  (x1154', [true; false]);
  (x1155', [true; true]);
  (x1156', [false; false]);
  (x1157', [true; false]);
  (x1158', [true; true]);
  (x1159', [false; false]);
  (x1160', [true; false]);
  (x1161', [true; true]);
  (x1162', [false; false]);
  (x1163', [true; false]);
  (x1164', [true; true]);
  (x1165', [false; false]);
  (x1166', [true; true]);
  (x1167', [false; false]);
  (x1168', [true; true]);
  (x1169', [false; false]);
  (x1170', [true; true]);
  (x1171', [false; false]);
  (x1172', [true; true]);
  (x1173', [false; false]);
  (x1174', [true; true]);
  (x1175', [false; false]);
  (x1176', [true; true]);
  (x1177', [false; false]);
  (x1178', [true; true]);
  (x1179', [false; false]);
  (x1180', [true; true]);
  (x1181', [false; false]);
  (x1182', [true; true]);
  (x1183', [false; false]);
  (x1184', [true; true]);
  (x1185', [false; false]);
  (x1186', [true; true]);
  (x1187', [false; false]);
  (x1188', [true; true]);
  (x1189', [false; false]);
  (x1190', [true; true]);
  (x1191', [false; false]);
  (x1192', [true; true]);
  (x1193', [false; false]);
  (x1194', [true; true]);
  (x1195', [false; false]);
  (x1196', [true; true]);
  (x1197', [false; false]);
  (x1198', [true; true]);
  (x1199', [false; false])].

(* List 27: the truth of the properties in a state *)
Definition truths13' : list (StateX * list bool) := [
  (x1200', [true; true]);
  (x1201', [false; false]);
  (x1202', [true; true]);
  (x1203', [false; false]);
  (x1204', [true; true]);
  (x1205', [false; false]);
  (x1206', [true; true]);
  (x1207', [false; false]);
  (x1208', [true; true]);
  (x1209', [false; false]);
  (x1210', [true; true]);
  (x1211', [false; false]);
  (x1212', [true; true]);
  (x1213', [false; false]);
  (x1214', [true; true]);
  (x1215', [false; false]);
  (x1216', [true; true]);
  (x1217', [false; false]);
  (x1218', [true; true]);
  (x1219', [false; false]);
  (x1220', [true; true]);
  (x1221', [false; false]);
  (x1222', [true; true]);
  (x1223', [false; false]);
  (x1224', [true; true]);
  (x1225', [false; false]);
  (x1226', [true; true]);
  (x1227', [false; false]);
  (x1228', [true; true]);
  (x1229', [false; false]);
  (x1230', [true; true]);
  (x1231', [false; false]);
  (x1232', [true; true]);
  (x1233', [false; false]);
  (x1234', [true; true]);
  (x1235', [false; false]);
  (x1236', [true; true]);
  (x1237', [false; false]);
  (x1238', [true; true]);
  (x1239', [false; false]);
  (x1240', [true; true]);
  (x1241', [false; false]);
  (x1242', [true; true]);
  (x1243', [false; false]);
  (x1244', [true; true]);
  (x1245', [false; false]);
  (x1246', [true; true]);
  (x1247', [false; false]);
  (x1248', [true; true]);
  (x1249', [false; false]);
  (x1250', [true; true]);
  (x1251', [false; false]);
  (x1252', [true; true]);
  (x1253', [false; false]);
  (x1254', [true; true]);
  (x1255', [false; false]);
  (x1256', [true; true]);
  (x1257', [false; false]);
  (x1258', [true; true]);
  (x1259', [false; false]);
  (x1260', [true; true]);
  (x1261', [false; false]);
  (x1262', [true; true]);
  (x1263', [false; false]);
  (x1264', [true; true]);
  (x1265', [false; false]);
  (x1266', [true; true]);
  (x1267', [false; false]);
  (x1268', [true; true]);
  (x1269', [false; false]);
  (x1270', [true; true]);
  (x1271', [false; false]);
  (x1272', [true; true]);
  (x1273', [false; false]);
  (x1274', [true; true]);
  (x1275', [false; false]);
  (x1276', [true; true]);
  (x1277', [false; false]);
  (x1278', [true; true]);
  (x1279', [false; false]);
  (x1280', [true; true]);
  (x1281', [false; false]);
  (x1282', [true; true]);
  (x1283', [false; false]);
  (x1284', [true; true]);
  (x1285', [false; false]);
  (x1286', [true; true]);
  (x1287', [false; false]);
  (x1288', [true; true]);
  (x1289', [false; false]);
  (x1290', [true; true]);
  (x1291', [false; false]);
  (x1292', [true; true]);
  (x1293', [false; false]);
  (x1294', [true; true]);
  (x1295', [false; false]);
  (x1296', [true; true]);
  (x1297', [false; false]);
  (x1298', [true; true]);
  (x1299', [false; false])].

(* List 28: the truth of the properties in a state *)
Definition truths14' : list (StateX * list bool) := [
  (x1300', [true; true]);
  (x1301', [false; false]);
  (x1302', [true; true]);
  (x1303', [true; true]);
  (x1304', [true; true]);
  (x1305', [true; true]);
  (x1306', [true; true]);
  (x1307', [true; true]);
  (x1308', [true; true]);
  (x1309', [true; true]);
  (x1310', [true; true]);
  (x1311', [true; true]);
  (x1312', [true; true]);
  (x1313', [true; true]);
  (x1314', [true; true]);
  (x1315', [true; true]);
  (x1316', [true; true]);
  (x1317', [true; true]);
  (x1318', [true; true]);
  (x1319', [true; true]);
  (x1320', [true; true]);
  (x1321', [true; true]);
  (x1322', [true; true]);
  (x1323', [true; true]);
  (x1324', [true; true]);
  (x1325', [true; true]);
  (x1326', [true; true]);
  (x1327', [true; true]);
  (x1328', [true; true]);
  (x1329', [true; true]);
  (x1330', [true; true]);
  (x1331', [true; true]);
  (x1332', [true; true]);
  (x1333', [true; true]);
  (x1334', [true; true]);
  (x1335', [true; true]);
  (x1336', [true; true]);
  (x1337', [true; true]);
  (x1338', [true; true]);
  (x1339', [true; true]);
  (x1340', [true; true]);
  (x1341', [true; true]);
  (x1342', [true; true]);
  (x1343', [true; true]);
  (x1344', [true; true]);
  (x1345', [true; true]);
  (x1346', [true; true]);
  (x1347', [true; true]);
  (x1348', [true; true]);
  (x1349', [true; true]);
  (x1350', [true; true]);
  (x1351', [true; true])].

Definition checked' : list (list bool) := [
  map next_ok' next1';
  map next_ok' next2';
  map next_ok' next3';
  map next_ok' next4';
  map next_ok' next5';
  map next_ok' next6';
  map next_ok' next7';
  map next_ok' next8';
  map next_ok' next9';
  map next_ok' next10';
  map next_ok' next11';
  map next_ok' next12';
  map next_ok' next13';
  map next_ok' next14';
  map truths_ok' truths1';
  map truths_ok' truths2';
  map truths_ok' truths3';
  map truths_ok' truths4';
  map truths_ok' truths5';
  map truths_ok' truths6';
  map truths_ok' truths7';
  map truths_ok' truths8';
  map truths_ok' truths9';
  map truths_ok' truths10';
  map truths_ok' truths11';
  map truths_ok' truths12';
  map truths_ok' truths13';
  map truths_ok' truths14'].

Definition all_cases : bool := every' (every' (fun b : bool => b)) checked'.

Theorem agree : all_cases = true.
Proof.
  first
    [ vm_compute; reflexivity
    | let w := eval vm_compute in (wrong' 1 checked') in
      fail 1 "These cases disagree, each as (list, case):" w ].
Qed.
