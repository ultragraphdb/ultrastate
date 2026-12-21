(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
(* Integer ranges as finite sets, and TLA+'s CHOOSE over them. A range
   lo..hi is the list zr lo hi; CHOOSE x \in S : P(x) is the first x of S
   with P(x) (rule R18), and the lemmas give the least and the greatest
   element that a CHOOSE of an extremum names. *)
From Stdlib Require Import ZArith Lia List Bool FinFun.
Import ListNotations.
Open Scope Z_scope.

Definition zr (lo hi : Z) : list Z := map (fun k => lo + Z.of_nat k) (seq 0 (Z.to_nat (hi - lo + 1))).
Definition choose (l : list Z) (P : Z -> bool) : Z := match find P l with Some x => x | None => 0 end.

Lemma zr_in : forall k lo hi, In k (zr lo hi) <-> lo <= k <= hi.
Proof.
  intros k lo hi. unfold zr. rewrite in_map_iff. split.
  - intros [j [Hj Hin]]. apply in_seq in Hin. lia.
  - intros H. exists (Z.to_nat (k - lo)). split; [lia|]. apply in_seq. lia.
Qed.
Lemma zr_nodup : forall lo hi, NoDup (zr lo hi).
Proof. intros lo hi. unfold zr. apply Injective_map_NoDup; [|apply seq_NoDup]. intros a b H. lia. Qed.
Lemma zr_length : forall lo hi, lo <= hi + 1 -> Z.of_nat (length (zr lo hi)) = hi - lo + 1.
Proof. intros lo hi H. unfold zr. rewrite length_map, length_seq. lia. Qed.

Lemma choose_in : forall l P, In (choose l P) l \/ choose l P = 0.
Proof. intros l P. unfold choose. destruct (find P l) eqn:E; [left; apply find_some in E; tauto | right; reflexivity]. Qed.
Lemma find_true : forall (f : Z -> bool) l x, In x l -> f x = true -> exists y, find f l = Some y.
Proof. intros f l x Hx Hf. destruct (find f l) eqn:E; [eauto|]. rewrite (find_none f l E x Hx) in Hf. discriminate. Qed.

Lemma max_exists : forall (l : list Z) (h : Z -> bool) (g : Z -> Z), (exists a, In a l /\ h a = true) ->
  exists a, In a l /\ h a = true /\ forall b, In b l -> h b = true -> g b <= g a.
Proof.
  induction l as [|x l IH]; intros h g [a [Ha Hh]]; [destruct Ha|].
  destruct (existsb h l) eqn:E.
  - apply existsb_exists in E. destruct (IH h g E) as [m [Hm [Hhm Hmax]]].
    destruct (h x) eqn:Ex; [destruct (Z.le_gt_cases (g x) (g m))|].
    + exists m. split; [right; exact Hm|]. split; [exact Hhm|]. intros b [<-|Hb] Hb2; [lia | apply Hmax; assumption].
    + exists x. split; [left; reflexivity|]. split; [exact Ex|]. intros b [<-|Hb] Hb2; [lia|]. specialize (Hmax b Hb Hb2). lia.
    + exists m. split; [right; exact Hm|]. split; [exact Hhm|]. intros b [<-|Hb] Hb2; [congruence | apply Hmax; assumption].
  - exists x. destruct Ha as [<-|Ha].
    + split; [left; reflexivity|]. split; [exact Hh|]. intros b [<-|Hb] Hb2; [lia|].
      assert (existsb h l = true) by (apply existsb_exists; eauto). congruence.
    + assert (existsb h l = true) by (apply existsb_exists; eauto). congruence.
Qed.
Lemma least_exists : forall (P : Z -> bool) n, 0 <= n -> P n = true ->
  exists m, 0 <= m <= n /\ P m = true /\ forall x, 0 <= x < m -> P x = false.
Proof.
  intros P n Hn. apply (Z_lt_induction (fun n => 0 <= n -> P n = true -> exists m, 0 <= m <= n /\ P m = true /\ forall x, 0 <= x < m -> P x = false)); [| exact Hn | exact Hn].
  clear n Hn. intros n IH Hn HP.
  destruct (existsb P (zr 0 (n - 1))) eqn:E.
  - apply existsb_exists in E. destruct E as [y [Hy Hpy]]. apply zr_in in Hy.
    destruct (IH y ltac:(lia) ltac:(lia) Hpy) as [m [Hm [Hpm Hl]]]. exists m. split; [lia|]. split; assumption.
  - exists n. split; [lia|]. split; [exact HP|]. intros x Hx. destruct (P x) eqn:Ex; [|reflexivity].
    assert (existsb P (zr 0 (n - 1)) = true) by (apply existsb_exists; exists x; rewrite zr_in; split; [lia | exact Ex]). congruence.
Qed.

Arguments zr : simpl never.
