(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
(* Majorities of the members 0..N-1: a boolean set f is a majority when it
   holds more than half the members (majb), and a predicate when a
   duplicate-free list of members satisfying it does (MajP). The lemma every
   quorum proof rests on: two majorities meet. *)
From Stdlib Require Import ZArith Lia List Bool.
From UltraState Require Import Ranges.
Import ListNotations.
Open Scope Z_scope.

Section Majority.
Variable N : Z.

Definition members : list Z := zr 0 (N - 1).
Definition Member (x : Z) : Prop := 0 <= x <= N - 1.
Definition card (f : Z -> bool) : Z := Z.of_nat (length (filter f members)).
Definition majb (f : Z -> bool) : bool := N <? 2 * card f.
Definition subsetb (a b : Z -> bool) : bool := forallb (fun p => negb (a p) || b p) members.
Definition MajP (P : Z -> Prop) : Prop :=
  exists l, NoDup l /\ (forall q, In q l -> Member q /\ P q) /\ N < 2 * Z.of_nat (length l).

Lemma members_in : forall q, In q members <-> Member q.
Proof. intros q. unfold members, Member. rewrite zr_in. lia. Qed.
Lemma members_nodup : NoDup members.
Proof. apply zr_nodup. Qed.
Lemma members_length : 0 <= N -> Z.of_nat (length members) = N.
Proof. intros. unfold members. rewrite zr_length; lia. Qed.

Lemma maj_mono : forall P Q : Z -> Prop, (forall q, Member q -> P q -> Q q) -> MajP P -> MajP Q.
Proof.
  intros P Q H [l [Hd [Hm Hn]]]. exists l. split; [exact Hd|]. split; [|exact Hn].
  intros q Hq. destruct (Hm q Hq) as [Hs Hp]. split; [exact Hs| apply H; assumption].
Qed.
Lemma maj_b : forall f, majb f = true -> MajP (fun q => f q = true).
Proof.
  unfold majb, card. intros f H. apply Z.ltb_lt in H.
  exists (filter f members). split; [apply NoDup_filter, members_nodup|]. split; [|exact H].
  intros q Hq. apply filter_In in Hq. destruct Hq as [Hin Hf]. split; [apply members_in; exact Hin|exact Hf].
Qed.
Lemma nodup_app_disjoint : forall (l1 l2 : list Z), NoDup l1 -> NoDup l2 ->
  (forall a, In a l1 -> ~ In a l2) -> NoDup (l1 ++ l2).
Proof.
  induction l1 as [|x l1 IH]; intros l2 H1 H2 Hd; simpl; [exact H2|].
  inversion H1; subst. constructor.
  - rewrite in_app_iff. intros [Hx|Hx]; [contradiction|]. exact (Hd x (or_introl eq_refl) Hx).
  - apply IH; auto. intros a Ha. apply Hd. right. exact Ha.
Qed.
Lemma majorities_meet : forall P Q : Z -> Prop, 0 <= N -> MajP P -> MajP Q -> exists a, Member a /\ P a /\ Q a.
Proof.
  intros P Q HN [l1 [D1 [M1 N1]]] [l2 [D2 [M2 N2]]].
  destruct (existsb (fun x => if in_dec Z.eq_dec x l2 then true else false) l1) eqn:E.
  - apply existsb_exists in E. destruct E as [a [Ha Hb]]. destruct (in_dec Z.eq_dec a l2) as [Hi|]; [|discriminate].
    exists a. destruct (M1 a Ha), (M2 a Hi). auto.
  - exfalso. assert (Hd : forall a, In a l1 -> ~ In a l2).
    { intros a Ha Hi. assert (existsb (fun x => if in_dec Z.eq_dec x l2 then true else false) l1 = true).
      { apply existsb_exists. exists a. split; [exact Ha|]. destruct (in_dec Z.eq_dec a l2); [reflexivity|contradiction]. }
      congruence. }
    assert (Hi : incl (l1 ++ l2) members).
    { intros a Ha. apply members_in. apply in_app_iff in Ha. destruct Ha as [Ha|Ha]; [apply (M1 a Ha)|apply (M2 a Ha)]. }
    pose proof (NoDup_incl_length (nodup_app_disjoint l1 l2 D1 D2 Hd) Hi) as L. rewrite length_app in L.
    pose proof (members_length HN). lia.
Qed.
Lemma subsetb_spec : forall a b, subsetb a b = true -> forall p, Member p -> a p = true -> b p = true.
Proof.
  unfold subsetb. intros a b H p Hp Ha. rewrite forallb_forall in H.
  specialize (H p (proj2 (members_in p) Hp)). rewrite Ha in H. simpl in H. exact H.
Qed.
Lemma maj_subset : forall a b, subsetb a b = true -> majb a = true -> majb b = true.
Proof.
  intros a b Hs Ha. unfold majb, card in *. apply Z.ltb_lt in Ha. apply Z.ltb_lt.
  assert (length (filter a members) <= length (filter b members))%nat; [|lia].
  unfold subsetb in Hs. rewrite forallb_forall in Hs. clear Ha. induction members as [|x l IH]; [simpl; lia|].
  simpl. pose proof (Hs x (or_introl eq_refl)) as Hx.
  assert (IH' : (length (filter a l) <= length (filter b l))%nat) by (apply IH; intros y Hy; apply Hs; right; exact Hy).
  destruct (a x), (b x); simpl in *; lia.
Qed.
End Majority.

Arguments majb : simpl never.
Arguments subsetb : simpl never.
