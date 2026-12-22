(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
(* Counting changes no field heard, and a server that has counted to Max stays
   there. The generated attempts do not find the other server to look at. *)
From Stdlib Require Import ZArith Lia Bool.
From UltraState Require Import Update.
From Proof Require Import Spec Terms Inv HeardOfFull_all.
Open Scope Z_scope.

Lemma L_HeardOfFull_all_Tick : forall C : Constants, Assumptions -> forall st st' p,
  Invariant st ->
  Server p -> True -> Moves p Tick st st' -> HeardOfFull_all st'.
Proof.
  intros C _ st st' p HI _ _ [HM _] q Hq.
  assert (Old : HeardOfFull_all st) by (unfold Invariant in HI; tauto).
  assert (Heard : forall r, heard (nodes st' r) = heard (nodes st r)).
  { intros r. rewrite HM. unfold upd. simpl. destruct (Z.eqb_spec r p); subst; auto.
    destruct (count (nodes st p) <? Max); reflexivity. }
  assert (Kept : forall r, count (nodes st r) = Max -> count (nodes st' r) = Max).
  { intros r Hr. rewrite HM. unfold upd. simpl. destruct (Z.eqb_spec r p); subst; auto.
    rewrite (proj2 (Z.ltb_ge _ _)) by lia. exact Hr. }
  rewrite Heard. intros Hh. exact (Kept _ (Old q Hq Hh)).
Qed.
