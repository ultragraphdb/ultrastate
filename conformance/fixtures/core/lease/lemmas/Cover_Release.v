(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
From Stdlib Require Import ZArith Lia List Bool.
From UltraState Require Import Ranges Majority Update Finite Sequences Tables Tactic.
From UltraStep Require Import Step Cover.
From Proof Require Import Spec Names Cases_Release.
Import ListNotations.
Open Scope Z_scope.

Local Instance _inst : Constants := mkConstants 2 10 3 100.

Lemma key_in_Release : forall (k_holder : Z) (ke_client : Z), (0 <= k_holder <= 1 \/ k_holder = (-1)) -> 0 <= ke_client <= 1 -> In (k_holder, ke_client) keys_Release.
Proof.
  intros. unfold keys_Release. unfold_domains. first [ key_script | in_keys; first [ key_value | cbn [In]; rewrite ?zr_in; lia ] ].
Qed.

Lemma cover_ok_Release : cover2 _ _ matches_Release differ_Release keys_Release (map fst Cases_Release.cases_Release) = true.
Proof. vm_compute. reflexivity. Qed.

Lemma Cover_Release : forall (s : Node) (a_client : Z),
NodeOK s -> EventOK (Release a_client) ->
exists c c', In c (map fst Cases_Release.cases_Release) /\ In c' (map fst Cases_Release.cases_Release) /\
    snd c = (Release a_client) /\ holder (fst c) = holder s /\ snd c' = (Release a_client) /\ holder (fst c') = holder s /\
    now (fst c) <> now (fst c') /\ deadline (fst c) <> deadline (fst c').
Proof.
intros. unfold_domains. unfold Member in *. repeat match goal with H : _ |- _ => progress cbn in H end. repeat norm_flat.
assert (Hk : In ((holder s), a_client) keys_Release) by (apply (key_in_Release (holder s) a_client); repeat split; rewrite ?length_map; try match goal with | _Hx : In _ (map _ (zr _ _)) |- _ => let _y := fresh "_y" in let _Hy := fresh "_Hy" in apply in_map_iff in _Hx; destruct _Hx as [_y [<- _Hy]]; apply zr_in in _Hy; repeat match goal with H : forall _z, _ |- _ => first [ add_once (H _y ltac:(lia)) | add_once (H _y ltac:(assumption)) ] end end; first [ reflexivity | dom_tac | intuition lia ]).
pose proof (cover2_in _ _ matches_Release differ_Release keys_Release (map fst Cases_Release.cases_Release) cover_ok_Release ((holder s), a_client) Hk) as Hfound.
  cover2_script Hfound matches_Release differ_Release.
Qed.

Lemma cases_check_Release : forallb check_Release Cases_Release.cases_Release = true.
Proof. exact Cases_Release.check_Release_all. Qed.
