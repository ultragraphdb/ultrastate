(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
From Stdlib Require Import ZArith Lia List Bool.
From UltraState Require Import Ranges Majority Update Finite Sequences Tables Tactic.
From UltraStep Require Import Step Cover.
From Proof Require Import Spec Names Cases_Acquire.
Import ListNotations.
Open Scope Z_scope.

Local Instance _inst : Constants := mkConstants 2 10 3 100.

Lemma key_in_Acquire : forall (k_now : Z) (k_holder : Z) (k_deadline : Z) (ke_client : Z), 0 <= k_now <= 100 -> (0 <= k_holder <= 1 \/ k_holder = (-1)) -> 0 <= k_deadline <= 110 -> 0 <= ke_client <= 1 -> In (((k_now, k_holder), k_deadline), ke_client) keys_Acquire.
Proof.
  intros. unfold keys_Acquire. unfold_domains. first [ key_script | in_keys; first [ key_value | cbn [In]; rewrite ?zr_in; lia ] ].
Qed.

Lemma cover_ok_Acquire : cover1 _ _ matches_Acquire keys_Acquire (map fst Cases_Acquire.cases_Acquire) = true.
Proof. vm_compute. reflexivity. Qed.

Lemma Cover_Acquire : forall (s : Node) (a_client : Z),
NodeOK s -> EventOK (Acquire a_client) ->
exists c, In c (map fst Cases_Acquire.cases_Acquire) /\ snd c = (Acquire a_client) /\ now (fst c) = now s /\ holder (fst c) = holder s /\ deadline (fst c) = deadline s.
Proof.
intros. unfold_domains. unfold Member in *. repeat match goal with H : _ |- _ => progress cbn in H end. repeat norm_flat.
assert (Hk : In ((((now s), (holder s)), (deadline s)), a_client) keys_Acquire) by (apply (key_in_Acquire (now s) (holder s) (deadline s) a_client); repeat split; rewrite ?length_map; try match goal with | _Hx : In _ (map _ (zr _ _)) |- _ => let _y := fresh "_y" in let _Hy := fresh "_Hy" in apply in_map_iff in _Hx; destruct _Hx as [_y [<- _Hy]]; apply zr_in in _Hy; repeat match goal with H : forall _z, _ |- _ => first [ add_once (H _y ltac:(lia)) | add_once (H _y ltac:(assumption)) ] end end; first [ reflexivity | dom_tac | intuition lia ]).
pose proof (cover1_in _ _ matches_Acquire keys_Acquire (map fst Cases_Acquire.cases_Acquire) cover_ok_Acquire ((((now s), (holder s)), (deadline s)), a_client) Hk) as Hfound.
  cover1_script Hfound matches_Acquire.
Qed.

Lemma cases_check_Acquire : forallb check_Acquire Cases_Acquire.cases_Acquire = true.
Proof. exact Cases_Acquire.check_Acquire_all. Qed.
