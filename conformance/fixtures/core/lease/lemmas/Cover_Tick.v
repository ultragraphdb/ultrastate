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

Local Instance _inst : Constants := mkConstants 2 10 3 100.

Lemma key_in_Tick : forall (k_now : Z) (ke_time : Z), 0 <= k_now <= 100 -> 0 <= ke_time <= 100 -> In (k_now, ke_time) keys_Tick.
Proof.
  intros. unfold keys_Tick. unfold_domains. first [ key_script | in_keys; first [ key_value | cbn [In]; rewrite ?zr_in; lia ] ].
Qed.

Lemma cover_ok_Tick : cover2 _ _ matches_Tick differ_Tick keys_Tick (map fst Cases_Tick.cases_Tick) = true.
Proof. vm_compute. reflexivity. Qed.

Lemma Cover_Tick : forall (s : Node) (a_time : Z),
NodeOK s -> EventOK (Tick a_time) ->
exists c c', In c (map fst Cases_Tick.cases_Tick) /\ In c' (map fst Cases_Tick.cases_Tick) /\
    snd c = (Tick a_time) /\ now (fst c) = now s /\ snd c' = (Tick a_time) /\ now (fst c') = now s /\
    holder (fst c) <> holder (fst c') /\ deadline (fst c) <> deadline (fst c').
Proof.
intros. unfold_domains. unfold Member in *. repeat match goal with H : _ |- _ => progress cbn in H end. repeat norm_flat.
assert (Hk : In ((now s), a_time) keys_Tick) by (apply (key_in_Tick (now s) a_time); repeat split; rewrite ?length_map; try match goal with | _Hx : In _ (map _ (zr _ _)) |- _ => let _y := fresh "_y" in let _Hy := fresh "_Hy" in apply in_map_iff in _Hx; destruct _Hx as [_y [<- _Hy]]; apply zr_in in _Hy; repeat match goal with H : forall _z, _ |- _ => first [ add_once (H _y ltac:(lia)) | add_once (H _y ltac:(assumption)) ] end end; first [ reflexivity | dom_tac | intuition lia ]).
pose proof (cover2_in _ _ matches_Tick differ_Tick keys_Tick (map fst Cases_Tick.cases_Tick) cover_ok_Tick ((now s), a_time) Hk) as Hfound.
  cover2_script Hfound matches_Tick differ_Tick.
Qed.

Lemma cases_check_Tick : forallb check_Tick Cases_Tick.cases_Tick = true.
Proof. exact Cases_Tick.check_Tick_all. Qed.
