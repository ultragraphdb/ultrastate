(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
(* The facts of the protocol that the generated tactic uses: a chosen decree
   stays chosen, a decree stays safe at a ballot, and what no step undoes. *)
From Stdlib Require Import ZArith Lia List Bool.
From UltraState Require Import Ranges Majority Update Finite Cluster Tactic.
From Proof Require Import Spec Terms.
Import ListNotations.
Open Scope Z_scope.

Section Facts.
Context {C : Constants}.

(* Votes only grow, so a chosen decree stays chosen. *)
Lemma chosen_stays : forall s s' d, chosen s d ->
  (forall a x, votes s a x -> votes s' a x) -> chosen s' d.
Proof.
  unfold chosen, ChosenAt, VotedFor. intros s s' d [Hd [b [Hb [Q [HQ [Hm Hv]]]]]] H.
  split; [exact Hd|]. exists b. split; [exact Hb|]. exists Q. auto.
Qed.

(* A decree that every member of a majority voted for at one ballot is chosen. *)
Lemma chosen_by : forall s b d f, majb N f = true ->
  (forall a, Priest a -> f a = true -> votes s a (b, d)) ->
  0 <= b <= MaxBallot -> 0 <= d <= MaxDecree -> chosen s d.
Proof.
  intros s b d f Hm Hv Hb Hd. split; [exact Hd|]. exists b. split; [exact Hb|].
  destruct (subset_of_all (members N) f) as [Q [HQ E]]. exists Q. split; [exact HQ|]. split.
  - unfold majb, card in *. rewrite (filter_ext_in Q f (members N)); [exact Hm|].
    intros a Ha. apply eq_true_iff_eq. rewrite E. tauto.
  - intros a Ha Hq. apply E in Hq. apply Hv; tauto.
Qed.

(* A step that lowers no nextBal, and adds no vote below its voter's nextBal,
   leaves a decree safe. *)
Lemma safe_stays : forall s s' b d, Safe s b d ->
  (forall a x, votes s a x -> votes s' a x) ->
  (forall a, nextBal (nodes s a) <= nextBal (nodes s' a)) ->
  (forall a x w, votes s' a (x, w) -> votes s a (x, w) \/ nextBal (nodes s a) <= x) ->
  Safe s' b d.
Proof.
  unfold Safe, DidNotVoteAt, VotedFor, maxBal.
  intros s s' b d [Q [HQ [Hm [Hb [c [Hc [Hv Hn]]]]]]] V B N'.
  exists Q. split; [exact HQ|]. split; [exact Hm|]. split.
  - intros a Ha Hq. specialize (Hb a Ha Hq). specialize (B a). lia.
  - exists c. split; [exact Hc|]. split.
    + intros H. destruct (Hv H) as [a [Ha [Hq Hx]]]. exists a. auto.
    + intros x Hx a Ha Hq v Hd H. destruct (N' a x v H) as [Ho|Hge].
      * exact (Hn x Hx a Ha Hq v Hd Ho).
      * specialize (Hb a Ha Hq). lia.
Qed.

Ltac step_cases :=
  intros; match goal with e : Event |- _ => destruct e end;
  unfold Step, Quiet, Send, Blank in *; simpl in *;
  repeat match goal with |- context [if ?c then _ else _] => destruct c eqn:? end; simpl in *;
  repeat match goal with
  | H : (_ && _)%bool = true |- _ => apply andb_true_iff in H; destruct H
  | H : (_ || _)%bool = true |- _ => apply orb_true_iff in H; destruct H
  | H : (_ =? _) = true |- _ => apply Z.eqb_eq in H
  | H : (_ <=? _) = true |- _ => apply Z.leb_le in H
  end; try congruence; try lia.
Lemma step_next_bal : forall s e, nextBal s <= nextBal (node (Step s e)).
Proof. step_cases. Qed.
Lemma step_prev_bal : forall s e, Buggy = false ->
  prevBal (node (Step s e)) <> prevBal s -> nextBal s <= prevBal (node (Step s e)).
Proof. step_cases. Qed.

(* What the two lemmas above ask of a step. *)
Lemma step_facts : forall p e st st', Assumptions -> Moves p e st st' ->
  (forall a x, votes st a x -> votes st' a x) /\
  (forall a, nextBal (nodes st a) <= nextBal (nodes st' a)) /\
  (forall a x w, votes st' a (x, w) -> votes st a (x, w) \/ nextBal (nodes st a) <= x).
Proof.
  intros p e st st' HA [Hn [_ Hv]]. assert (HB : Buggy = false) by apply HA. split; [|split].
  - intros a x H. apply Hv. destruct (negb _); [destruct (a =? p); [left|]|]; exact H.
  - intros a. rewrite Hn. unfold upd. destruct (a =? p) eqn:E; [|lia].
    apply Z.eqb_eq in E. subst. apply step_next_bal.
  - intros a x w H. apply Hv in H. destruct (negb _) eqn:E; [|left; exact H].
    destruct (a =? p) eqn:F; [|left; exact H]. apply Z.eqb_eq in F. subst.
    apply negb_true_iff, Z.eqb_neq in E. destruct H as [H|H]; [left; exact H|right].
    injection H as -> ->. apply step_prev_bal; assumption.
Qed.

(* What the arithmetic cannot see in a modulus and in a CHOOSE. The owner's range is
   spelled out: as a member, each owner would give the facts of its ballot's owner,
   without end. *)
Lemma owner_ok : forall b, 0 <= N -> N <> 0 -> 0 <= Owner b <= N - 1.
Proof. intros b H0 H1. unfold Owner. pose proof (Z.mod_pos_bound b N). lia. Qed.
Lemma max_vote_dec_ok : forall s, 0 <= N -> N <> 0 -> NodeOK s ->
  0 <= MaxVoteDec s <= MaxDecree \/ MaxVoteDec s = NoDecree.
Proof.
  intros s H0 H1 Hs. unfold NodeOK, VoteSlotOK in Hs. destruct Hs as [_ [_ [_ [_ [_ [_ [Hv _]]]]]]].
  assert (H : forall q, Priest q ->
    0 <= dec (prevVotes s q) <= MaxDecree \/ dec (prevVotes s q) = NoDecree).
  { intros q Hq. destruct (Hv q Hq) as [Ht Hf]. destruct (got (prevVotes s q)); [apply Ht; reflexivity|].
    right. rewrite (Hf eq_refl). reflexivity. }
  unfold MaxVoteDec. cbv zeta. destruct (MaxVoteBal s =? NoBallot); [right; reflexivity|].
  match goal with |- context [choose (members N) ?P] => destruct (choose_in (members N) P) as [Hi|Hi] end.
  - apply H, members_in, Hi.
  - rewrite Hi. apply H. unfold Member. lia.
Qed.
End Facts.

(* The hooks of the generated tactic. *)
Ltac facts_first :=
  match goal with
  | HA : Assumptions, HM : Moves _ _ _ _ |- _ => pose proof (step_facts _ _ _ _ HA HM)
  end.
Ltac facts_known :=
  match goal with
  | H0 : 0 <= N, H1 : N <> 0 |- context [Owner ?b] => add_once (owner_ok b H0 H1)
  | H0 : 0 <= N, H1 : N <> 0, H : context [Owner ?b] |- _ => add_once (owner_ok b H0 H1)
  | H0 : 0 <= N, H1 : N <> 0, H : NodeOK ?s |- context [MaxVoteDec ?s] =>
      add_once (max_vote_dec_ok s H0 H1 H)
  end.
Ltac facts_close :=
  match goal with
  | H : chosen ?s ?d |- chosen ?s' ?d => apply (chosen_stays s s' d H); assumption
  | H : majb N ?f = true |- chosen ?s ?d =>
      eapply (chosen_by s _ d f H); [intros; solve [eauto 6] | lia | lia]
  | H : Safe ?s ?b ?d |- Safe ?s' ?b ?d => apply (safe_stays s s' b d H); assumption
  end.
