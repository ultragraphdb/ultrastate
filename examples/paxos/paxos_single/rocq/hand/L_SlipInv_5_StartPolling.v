(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
(* SlipInv_5 at StartPolling: the decree a leader proposes is safe at its ballot.
   It rests on the Paxos lemma, reports_show_safe. *)
From Stdlib Require Import ZArith Lia List Bool.
From UltraState Require Import Ranges Majority Update Finite Cluster Tactic.
From Proof Require Import Spec Terms Facts Crush Inv TypeOK_nodes TypeOK_votes SlipInv_2 SlipInv_5.
Import ListNotations.
Open Scope Z_scope.

Section Reports.
Context {C : Constants}.

Lemma has_bal : forall s p, HasBal s p = true <->
  got (prevVotes s p) = true /\ bal (prevVotes s p) <> NoBallot.
Proof. intros. unfold HasBal. rewrite andb_true_iff, negb_true_iff, Z.eqb_neq. tauto. Qed.

(* MaxVoteBal and MaxVoteDec are the ballot and the decree of a greatest reported vote. *)
Lemma max_vote_is : forall s r, NodeOK s -> Priest r -> HasBal s r = true ->
  0 <= MaxVoteBal s <= MaxBallot /\
  (forall p, Priest p -> HasBal s p = true -> bal (prevVotes s p) <= MaxVoteBal s) /\
  exists q, Priest q /\ HasBal s q = true /\ bal (prevVotes s q) = MaxVoteBal s /\
    dec (prevVotes s q) = MaxVoteDec s.
Proof.
  intros s r Hs Hr Hh. unfold NodeOK, VoteSlotOK in Hs. destruct Hs as [_ [_ [_ [_ [_ [_ [Hv _]]]]]]].
  assert (Hb : forall p, Priest p -> HasBal s p = true -> 0 <= bal (prevVotes s p) <= MaxBallot).
  { intros p Hp Hhp. apply has_bal in Hhp. destruct Hhp as [Hg Hn].
    destruct (Hv p Hp) as [Ht _]. destruct (Ht Hg) as [[H|H] _]; [exact H | contradiction]. }
  destruct (max_exists (members N) (HasBal s) (fun p => bal (prevVotes s p))) as [m [Hm [Hhm Hmax]]].
  { exists r. rewrite members_in. split; assumption. }
  rewrite members_in in Hm.
  set (P := fun x => existsb (fun p => HasBal s p && (bal (prevVotes s p) =? x)) (members N) &&
                     forallb (fun p => negb (HasBal s p) || (bal (prevVotes s p) <=? x)) (members N)).
  assert (HPm : P (bal (prevVotes s m)) = true).
  { unfold P. apply andb_true_iff. split.
    - apply existsb_exists. exists m. rewrite members_in, Hhm, Z.eqb_refl. auto.
    - apply forallb_forall. intros p Hp. destruct (HasBal s p) eqn:E; [|reflexivity]. simpl.
      apply Z.leb_le. apply (Hmax p Hp E). }
  assert (HM : P (MaxVoteBal s) = true /\ 0 <= MaxVoteBal s <= MaxBallot).
  { unfold MaxVoteBal. replace (existsb _ (members N)) with true
      by (symmetry; apply existsb_exists; exists r; rewrite members_in; auto).
    destruct (find_true P (zr 0 MaxBallot) (bal (prevVotes s m))) as [y Hy]; [|exact HPm|].
    { rewrite zr_in. apply (Hb m Hm Hhm). }
    unfold choose. fold P. rewrite Hy. apply find_some in Hy. destruct Hy as [Hy1 Hy2].
    rewrite zr_in in Hy1. split; assumption. }
  destruct HM as [HM HB]. unfold P in HM. apply andb_true_iff in HM. destruct HM as [Hex Hle].
  rewrite forallb_forall in Hle. split; [exact HB|]. split.
  { intros p Hp Hhp. specialize (Hle p (proj2 (members_in N p) Hp)). rewrite Hhp in Hle.
    apply Z.leb_le. exact Hle. }
  apply existsb_exists in Hex. destruct Hex as [p0 [Hp0 Ht0]]. apply members_in in Hp0.
  set (top := fun p => HasBal s p && (bal (prevVotes s p) =? MaxVoteBal s)).
  destruct (least_exists top p0) as [q [Hq [Htq Hlq]]]; [unfold Member in Hp0; lia | exact Ht0 |].
  set (F := fun p => HasBal s p && (bal (prevVotes s p) =? MaxVoteBal s) &&
                     forallb (fun x => negb (top x)) (members p)).
  assert (HF : F q = true).
  { unfold F. fold (top q). rewrite Htq. apply forallb_forall. intros x Hx.
    apply members_in in Hx. unfold Member in Hx. rewrite (Hlq x) by lia. reflexivity. }
  unfold MaxVoteDec. cbv zeta.
  destruct (MaxVoteBal s =? NoBallot) eqn:E; [apply Z.eqb_eq in E; unfold NoBallot in E; lia|].
  unfold choose. match goal with |- context [find ?G (members N)] => change G with F end.
  destruct (find_true F (members N) q) as [z Hz]; [|exact HF|].
  { apply members_in. unfold Member in *. lia. }
  rewrite Hz. apply find_some in Hz. destruct Hz as [Hz1 Hz2]. apply members_in in Hz1.
  unfold F in Hz2. apply andb_true_iff in Hz2. destruct Hz2 as [Hz2 _].
  apply andb_true_iff in Hz2. destruct Hz2 as [Hz2 Hz3]. apply Z.eqb_eq in Hz3. exists z. auto.
Qed.

(* The Paxos lemma: a majority of reports, each a promise for ballot b, shows the decree
   of the greatest reported vote safe at b, and any decree if none reports a vote. *)
Lemma reports_show_safe : forall st s b d, 0 <= N -> NodeOK s ->
  (forall a x w, Priest a -> votes st a (x, w) -> 0 <= w <= MaxDecree) ->
  majb N (Senders s) = true ->
  (forall q, Priest q -> got (prevVotes s q) = true ->
     Promise st q b (bal (prevVotes s q)) (dec (prevVotes s q))) ->
  (MaxVoteDec s = NoDecree \/ d = MaxVoteDec s) -> Safe st b d.
Proof.
  intros st s b d HN Hs Hd Hm Hp Hdec.
  destruct (subset_of_all (members N) (Senders s)) as [Q [HS HQ']].
  assert (HQ : forall a, Q a = true <-> Priest a /\ got (prevVotes s a) = true).
  { intros a. rewrite HQ', members_in. unfold Senders, Member.
    rewrite !andb_true_iff, !Z.leb_le. tauto. }
  assert (HQp : forall a, Q a = true -> Promise st a b (bal (prevVotes s a)) (dec (prevVotes s a))).
  { intros a Ha. apply HQ in Ha. apply Hp; tauto. }
  assert (HmQ : majb N Q = true).
  { unfold majb, card in *. rewrite (filter_ext_in Q (Senders s) (members N)); [exact Hm|].
    intros a Ha. apply eq_true_iff_eq. rewrite HQ'. tauto. }
  assert (Hne : exists a, Q a = true).
  { unfold majb, card in HmQ. apply Z.ltb_lt in HmQ.
    destruct (filter Q (members N)) as [|a l] eqn:Ef; [simpl in HmQ; lia|].
    exists a. apply (filter_In Q a (members N)). rewrite Ef. left. reflexivity. }
  unfold Safe, maxBal, VotedFor, DidNotVoteAt.
  exists Q. split; [exact HS|]. split; [exact HmQ|]. split.
  { intros a _ Ha. apply (HQp a Ha). }
  destruct (existsb (HasBal s) (members N)) eqn:Ex.
  - apply existsb_exists in Ex. destruct Ex as [r [Hr Hh]]. apply members_in in Hr.
    destruct (max_vote_is s r Hs Hr Hh) as [HMB [Hmax [q [Hq [Hhq [Hbq Hdq]]]]]].
    apply has_bal in Hhq. destruct Hhq as [Hgq Hnq].
    assert (HQq : Q q = true) by (apply HQ; auto).
    destruct (HQp q HQq) as [_ [Hlt [Hv _]]]. specialize (Hv Hnq). rewrite Hbq, Hdq in Hv.
    exists (MaxVoteBal s). split; [lia|]. split.
    + intros _. exists q. split; [exact Hq|]. split; [exact HQq|].
      destruct Hdec as [Hn|Hn]; [|rewrite Hn; exact Hv].
      pose proof (Hd _ _ _ Hq Hv) as HD. rewrite Hn in HD. unfold NoDecree in HD. lia.
    + intros x Hx a Hpa Ha w Hw Hvw. destruct (HQp a Ha) as [_ [_ [_ Hle]]].
      specialize (Hle x w Hvw ltac:(lia)). destruct (HasBal s a) eqn:Eh.
      * specialize (Hmax a Hpa Eh). lia.
      * assert (Hb : bal (prevVotes s a) = NoBallot).
        { destruct (Z.eq_dec (bal (prevVotes s a)) NoBallot) as [H|H]; [exact H|].
          assert (HasBal s a = true) by (apply has_bal; apply HQ in Ha; tauto). congruence. }
        unfold NoBallot in Hb. lia.
  - assert (Hall : forall a, Q a = true -> bal (prevVotes s a) = NoBallot).
    { intros a Ha. destruct (Z.eq_dec (bal (prevVotes s a)) NoBallot) as [H|H]; [exact H|].
      apply HQ in Ha. assert (existsb (HasBal s) (members N) = true); [|congruence].
      apply existsb_exists. exists a. rewrite members_in, has_bal. tauto. }
    unfold NoBallot in Hall. exists (-1). split.
    { destruct Hne as [a Ha]. destruct (HQp a Ha) as [_ [Hlt _]]. rewrite (Hall a Ha) in Hlt. lia. }
    split; [intros H; lia|]. intros x Hx a _ Ha w Hw Hvw. destruct (HQp a Ha) as [_ [_ [_ Hle]]].
    specialize (Hle x w Hvw ltac:(lia)). rewrite (Hall a Ha) in Hle. lia.
Qed.
End Reports.

Lemma L_SlipInv_5_StartPolling : forall C : Constants, Assumptions -> forall st st' p a1 a2,
  Invariant st ->
  Priest p -> SubsetOf (members N) a1 /\ 0 <= a2 <= MaxDecree -> Moves p (StartPolling a1 a2) st st' ->
  SlipInv_5 st'.
Proof.
  intros C HA st st' p q d HI Hp _ HM.
  assert (Hn : TypeOK_nodes st) by (unfold Invariant in HI; tauto).
  assert (Hv : TypeOK_votes st) by (unfold Invariant in HI; tauto).
  assert (H2 : SlipInv_2 st) by (unfold Invariant in HI; tauto).
  assert (H5 : SlipInv_5 st) by (unfold Invariant in HI; tauto).
  destruct (step_facts _ _ _ _ HA HM) as [F1 [F2 F3]]. destruct HM as [Hs _].
  unfold SlipInv_5. intros a Ha Hpol. rewrite Hs in *. unfold upd in *.
  destruct (a =? p) eqn:E; [apply Z.eqb_eq in E; subst a|].
  - simpl in Hpol |- *. destruct (Status_eqb (status (nodes st p)) Trying && majb N q &&
      subsetb N q (Senders (nodes st p))) eqn:G; simpl in Hpol |- *.
    + apply andb_true_iff in G. destruct G as [G Gs]. apply andb_true_iff in G. destruct G as [Gt Gm].
      apply (safe_stays st st'); [|exact F1|exact F2|exact F3].
      apply (reports_show_safe st (nodes st p)).
      * unfold Assumptions in HA. tauto.
      * exact (Hn p Hp).
      * intros b x w Hb Hx. exact (proj2 (Hv b Hb x w Hx)).
      * exact (maj_subset N q _ Gs Gm).
      * intros r Hr Hg. apply H2; [exact Hp| |exact Hr|exact Hg].
        apply Status_eqb_is in Gt. rewrite Gt. discriminate.
      * destruct (MaxVoteDec (nodes st p) =? NoDecree) eqn:Em;
          [left; apply Z.eqb_eq; exact Em | right; reflexivity].
    + apply (safe_stays st st'); [apply H5; assumption|exact F1|exact F2|exact F3].
  - apply (safe_stays st st'); [apply H5; assumption|exact F1|exact F2|exact F3].
Qed.
