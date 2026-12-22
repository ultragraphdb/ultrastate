(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
(* TLA+'s sequences as lists (rule R16): Len, the element at an index from 1,
   and whether a sequence is empty. TLA+ gives an element beyond the ends no
   value; here it is d. *)
From Stdlib Require Import ZArith List Bool.
From UltraState Require Import Finite.
Import ListNotations.
Open Scope Z_scope.

Definition len {A : Type} (l : list A) : Z := Z.of_nat (length l).
Definition elt {A : Type} (d : A) (l : list A) (i : Z) : A :=
  if 1 <=? i then nth (Z.to_nat (i - 1)) l d else d.
Definition nilb {A : Type} (l : list A) : bool := match l with [] => true | _ :: _ => false end.

Lemma d_nil : forall {A : Type} (l : list A), decides (l = []) (nilb l).
Proof. unfold decides. intros A [|a l]; simpl; split; congruence. Qed.
Lemma d_nil_left : forall {A : Type} (l : list A), decides ([] = l) (nilb l).
Proof. unfold decides. intros A [|a l]; simpl; split; congruence. Qed.

Arguments len : simpl never.
Arguments elt : simpl never.
