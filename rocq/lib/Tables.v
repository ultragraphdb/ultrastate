(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
(* A function on a..b as the list of its values (rule R24), so that Rocq's =
   on a message that holds one is TLA+'s. *)
From Stdlib Require Import ZArith List Lia.
From UltraState Require Import Ranges.
Import ListNotations.
Open Scope Z_scope.

(* The table of f on a..b. *)
Definition tabulate {A : Type} (a b : Z) (f : Z -> A) : list A := map f (zr a b).
(* The function of the table l, whose first value is that of a; d beyond its ends. *)
Definition look {A : Type} (d : A) (a : Z) (l : list A) (x : Z) : A :=
  if a <=? x then nth (Z.to_nat (x - a)) l d else d.
(* Whether l has one value for each element of a..b. *)
Definition is_table {A : Type} (a b : Z) (l : list A) : Prop := length l = length (zr a b).

Lemma is_table_tabulate : forall {A : Type} a b (f : Z -> A), is_table a b (tabulate a b f).
Proof. intros. unfold is_table, tabulate. apply length_map. Qed.
