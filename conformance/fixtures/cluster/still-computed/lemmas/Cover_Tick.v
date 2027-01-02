(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
From Stdlib Require Import ZArith Lia List Bool.
From UltraState Require Import Ranges Majority Update Finite Sequences Tables Tactic.
From UltraStep Require Import Step Cover.
From Proof Require Import Spec Names Cases_Tick.
Import ListNotations.
Open Scope Z_scope.

Local Instance _inst : Constants := mkConstants 2 2.

Lemma key_in_Tick : forall (k_count : Z), 0 <= k_count <= 2 -> In k_count keys_Tick.
Proof.
  intros. unfold keys_Tick. unfold_domains. first [ key_script | in_keys; first [ key_value | cbn [In]; rewrite ?zr_in; lia ] ].
Qed.

Lemma cover_ok_Tick : cover2 _ _ matches_Tick differ_Tick keys_Tick (map fst Cases_Tick.cases_Tick) = true.
Proof. vm_compute. reflexivity. Qed.

Lemma Cover_Tick : forall (s : Node),
NodeOK s -> LocalEventOK Tick ->
exists c c', In c (map fst Cases_Tick.cases_Tick) /\ In c' (map fst Cases_Tick.cases_Tick) /\
    snd c = Tick /\ count (fst c) = count s /\ snd c' = Tick /\ count (fst c') = count s /\
    me (fst c) <> me (fst c') /\ heard (fst c) <> heard (fst c').
Proof.
intros. unfold_domains. unfold Member in *. repeat match goal with H : _ |- _ => progress cbn in H end. repeat norm_flat.
assert (Hk : In (count s) keys_Tick) by (apply (key_in_Tick (count s)); repeat split; rewrite ?length_map; try match goal with | _Hx : In _ (map _ (zr _ _)) |- _ => let _y := fresh "_y" in let _Hy := fresh "_Hy" in apply in_map_iff in _Hx; destruct _Hx as [_y [<- _Hy]]; apply zr_in in _Hy; repeat match goal with H : forall _z, _ |- _ => first [ add_once (H _y ltac:(lia)) | add_once (H _y ltac:(assumption)) ] end end; first [ reflexivity | dom_tac | intuition lia ]).
pose proof (cover2_in _ _ matches_Tick differ_Tick keys_Tick (map fst Cases_Tick.cases_Tick) cover_ok_Tick (count s) Hk) as Hfound.
  cover2_script Hfound matches_Tick differ_Tick.
Qed.

Lemma cases_check_Tick : forallb check_Tick Cases_Tick.cases_Tick = true.
Proof. exact Cases_Tick.check_Tick_all. Qed.
