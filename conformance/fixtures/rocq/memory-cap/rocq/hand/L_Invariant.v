(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
(* Every step keeps the invariant, by a proof that takes more memory than the cap of the case. *)
From Stdlib Require Import ZArith Lia List Bool.
From UltraState Require Import Tactic.
From Proof Require Import Spec Inv.
Open Scope Z_scope.

(* A list that the kernel builds in full. *)
Lemma large : Z.of_nat (length (List.repeat 0 (Z.to_nat 20000000))) = 20000000.
Proof. vm_compute. reflexivity. Qed.

Lemma L_Invariant : forall C : Constants, Assumptions ->
  forall st st', Invariant st -> Next st st' -> Invariant st'.
Proof.
  intros C HA [s G] [s' G'] [[HN HG] [HD HC]] [e [He [Hs Hg]]].
  unfold Assumptions in HA. unfold DeadlineNear, GrantsCovered in *. simpl in *. subst s'.
  (* What is known of a grant before the step, as one fact. *)
  assert (Old : forall g, G g -> GrantOK g /\
    ((client g = holder s /\ until g <= deadline s) \/ until g + Drift <= now s)) by auto.
  clear HG HC. unfold Invariant, TypeOK, DeadlineNear, GrantsCovered. simpl.
  destruct e as [t|c|c]; simpl in *; unfold Free in *; split_ifs; simpl in *;
    unfold NodeOK, GrantOK, Client, Nil in *; simpl;
    repeat split; intros; repeat norm_core; subst; simpl in *;
    repeat match goal with
    | H : G' _ |- _ => apply Hg in H
    | H : G _ |- _ => apply Old in H
    | _ => norm_core
    end; subst; simpl in *; lia.
Qed.
