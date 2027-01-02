(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
From Stdlib Require Import ZArith Lia List Bool.
From UltraState Require Import Ranges Majority Update Finite Sequences Tables Tactic.
From UltraStep Require Import Step Cover.
From Proof Require Import Spec Names Cases_Tell.
Import ListNotations.
Open Scope Z_scope.

Local Instance _inst : Constants := mkConstants 2 2.

Lemma key_in_Tell : forall (k_me : Z) (k_count : Z) (ke_server : Z), 0 <= k_me <= 1 -> 0 <= k_count <= 2 -> 0 <= ke_server <= 1 -> In ((k_me, k_count), ke_server) keys_Tell.
Proof.
  intros. unfold keys_Tell. unfold_domains. first [ key_script | in_keys; first [ key_value | cbn [In]; rewrite ?zr_in; lia ] ].
Qed.

Lemma cover_ok_Tell : cover2 _ _ matches_Tell differ_Tell keys_Tell (map fst Cases_Tell.cases_Tell) = true.
Proof. vm_compute. reflexivity. Qed.

Lemma Cover_Tell : forall (s : Node) (a_server : Z),
NodeOK s -> LocalEventOK (Tell a_server) ->
exists c c', In c (map fst Cases_Tell.cases_Tell) /\ In c' (map fst Cases_Tell.cases_Tell) /\
    snd c = (Tell a_server) /\ me (fst c) = me s /\ count (fst c) = count s /\ snd c' = (Tell a_server) /\ me (fst c') = me s /\ count (fst c') = count s /\
    heard (fst c) <> heard (fst c').
Proof.
intros. unfold_domains. unfold Member in *. repeat match goal with H : _ |- _ => progress cbn in H end. repeat norm_flat.
assert (Hk : In (((me s), (count s)), a_server) keys_Tell) by (apply (key_in_Tell (me s) (count s) a_server); repeat split; rewrite ?length_map; try match goal with | _Hx : In _ (map _ (zr _ _)) |- _ => let _y := fresh "_y" in let _Hy := fresh "_Hy" in apply in_map_iff in _Hx; destruct _Hx as [_y [<- _Hy]]; apply zr_in in _Hy; repeat match goal with H : forall _z, _ |- _ => first [ add_once (H _y ltac:(lia)) | add_once (H _y ltac:(assumption)) ] end end; first [ reflexivity | dom_tac | intuition lia ]).
pose proof (cover2_in _ _ matches_Tell differ_Tell keys_Tell (map fst Cases_Tell.cases_Tell) cover_ok_Tell (((me s), (count s)), a_server) Hk) as Hfound.
  cover2_script Hfound matches_Tell differ_Tell.
Qed.

Lemma cases_check_Tell : forallb check_Tell Cases_Tell.cases_Tell = true.
Proof. exact Cases_Tell.check_Tell_all. Qed.
