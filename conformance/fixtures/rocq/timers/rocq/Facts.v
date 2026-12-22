(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
(* What the tactic cannot find of the CHOOSE in Earliest: that some deadline
   satisfies it, as the table has a slot. *)
From Stdlib Require Import ZArith Lia List Bool.
From UltraState Require Import Ranges Majority Update Finite Cluster Tactic.
From Proof Require Import Spec Terms.
Import ListNotations.
Open Scope Z_scope.

Section Facts.
Context {C : Constants}.

Lemma earliest_ok : forall s, 0 <= Slots -> Slots <> 0 -> NodeOK s ->
  0 <= Earliest s <= Never /\ (exists x, Slot x /\ due s x = Earliest s) /\
  forall x, Slot x -> Earliest s <= due s x.
Proof.
  intros s H0 H1 [Hd _].
  destruct (max_exists (members Slots) (fun _ => true) (fun x => - due s x)) as [m [Hm [_ Hl]]].
  { exists 0. split; [apply members_in; unfold Member; lia | reflexivity]. }
  apply members_in in Hm. unfold Earliest, choose.
  set (P := fun t => existsb _ _ && _).
  destruct (find_true P (zr 0 Never) (due s m)) as [t Ht]; [apply zr_in, Hd, Hm | |].
  - unfold P. apply andb_true_iff. split.
    + apply existsb_exists. exists m. split; [apply members_in, Hm | apply Z.eqb_refl].
    + apply forallb_forall. intros x Hx. apply Z.leb_le. specialize (Hl x Hx eq_refl). lia.
  - rewrite Ht. apply find_some in Ht. destruct Ht as [Hr Ht]. apply zr_in in Hr.
    unfold P in Ht. apply andb_true_iff in Ht. destruct Ht as [He Hf]. split; [exact Hr|]. split.
    + apply existsb_exists in He. destruct He as [x [Hx He]]. exists x.
      split; [apply members_in, Hx | apply Z.eqb_eq, He].
    + intros x Hx. rewrite forallb_forall in Hf. apply Z.leb_le, Hf, members_in, Hx.
Qed.
End Facts.

(* The hooks of the generated tactic. *)
Ltac facts_first := idtac.
Ltac facts_known :=
  match goal with
  | H0 : 0 <= Slots, H1 : Slots <> 0, H : NodeOK ?s |- _ => add_once (earliest_ok s H0 H1 H)
  end.
Ltac facts_close := fail.
