(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
From Stdlib Require Import ZArith Lia List Bool.
From UltraState Require Import Ranges Majority Update Finite Sequences Tables Tactic.
From UltraStep Require Import Step Cover.
From Proof Require Import Spec Names Cases_EvFull.
Import ListNotations.
Open Scope Z_scope.

Local Instance _inst : Constants := mkConstants 2 2.

Lemma key_in_EvFull : forall (k_heard : Z) (ke_to : Z) (ke_from : Z), (0 <= k_heard <= 1 \/ k_heard = (-1)) -> 0 <= ke_to <= 1 -> 0 <= ke_from <= 1 -> In ((k_heard, ke_to), ke_from) keys_EvFull.
Proof.
  intros. unfold keys_EvFull. unfold_domains. first [ key_script | in_keys; first [ key_value | cbn [In]; rewrite ?zr_in; lia ] ].
Qed.

Lemma cover_ok_EvFull : cover2 _ _ matches_EvFull differ_EvFull keys_EvFull (map fst Cases_EvFull.cases_EvFull) = true.
Proof. vm_compute. reflexivity. Qed.

Lemma Cover_EvFull : forall (s : Node) (a_to : Z) (a_from : Z),
NodeOK s -> MessageOK (Full a_to a_from) ->
exists c c', In c (map fst Cases_EvFull.cases_EvFull) /\ In c' (map fst Cases_EvFull.cases_EvFull) /\
    snd c = (EvFull a_to a_from) /\ heard (fst c) = heard s /\ snd c' = (EvFull a_to a_from) /\ heard (fst c') = heard s /\
    me (fst c) <> me (fst c') /\ count (fst c) <> count (fst c').
Proof.
intros. unfold_domains. unfold Member in *. repeat match goal with H : _ |- _ => progress cbn in H end. repeat norm_flat.
assert (Hk : In (((heard s), a_to), a_from) keys_EvFull) by (apply (key_in_EvFull (heard s) a_to a_from); repeat split; rewrite ?length_map; try match goal with | _Hx : In _ (map _ (zr _ _)) |- _ => let _y := fresh "_y" in let _Hy := fresh "_Hy" in apply in_map_iff in _Hx; destruct _Hx as [_y [<- _Hy]]; apply zr_in in _Hy; repeat match goal with H : forall _z, _ |- _ => first [ add_once (H _y ltac:(lia)) | add_once (H _y ltac:(assumption)) ] end end; first [ reflexivity | dom_tac | intuition lia ]).
pose proof (cover2_in _ _ matches_EvFull differ_EvFull keys_EvFull (map fst Cases_EvFull.cases_EvFull) cover_ok_EvFull (((heard s), a_to), a_from) Hk) as Hfound.
  cover2_script Hfound matches_EvFull differ_EvFull.
Qed.

Lemma cases_check_EvFull : forallb check_EvFull Cases_EvFull.cases_EvFull = true.
Proof. exact Cases_EvFull.check_EvFull_all. Qed.
