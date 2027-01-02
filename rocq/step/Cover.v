(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
(* That the cases of an arm cover: the keys are the values of what the arm reads, and the cases
   are written in the order of the keys. Nothing here names a specification. *)
From Stdlib Require Import ZArith Lia List Bool.
From UltraState Require Import Ranges Majority Finite Sequences Tables Tactic.
Import ListNotations.
Open Scope Z_scope.

(* Cover: the cases are written in the order of the keys, the values of what an arm reads. cover1 asks one case
   for each key, cover2 two that differ where the arm does not read. Both run once along the lists. *)
Section Cover.
Variables (K Case : Type) (matches : K -> Case -> bool) (differ : Case -> Case -> bool).
Fixpoint cover1 (keys : list K) (cs : list Case) : bool :=
  match keys, cs with
  | [], [] => true
  | k :: keys, c :: cs => matches k c && cover1 keys cs
  | _, _ => false
  end.
Fixpoint cover2 (keys : list K) (cs : list Case) : bool :=
  match keys, cs with
  | [], [] => true
  | k :: keys, c :: c' :: cs => matches k c && matches k c' && differ c c' && cover2 keys cs
  | _, _ => false
  end.
Lemma cover1_in : forall keys cs, cover1 keys cs = true -> forall k, In k keys ->
  exists c, In c cs /\ matches k c = true.
Proof.
  induction keys as [|k0 keys IH]; intros cs H k Hk; [destruct Hk|].
  destruct cs as [|c cs]; [discriminate H|]. simpl in H. apply andb_true_iff in H. destruct H as [H1 H2].
  destruct Hk as [<-|Hk].
  - exists c. split; [left; reflexivity | exact H1].
  - destruct (IH cs H2 k Hk) as [d [Hd Hm]]. exists d. split; [right; exact Hd | exact Hm].
Qed.
Lemma cover2_in : forall keys cs, cover2 keys cs = true -> forall k, In k keys ->
  exists c c', In c cs /\ In c' cs /\ matches k c = true /\ matches k c' = true /\ differ c c' = true.
Proof.
  induction keys as [|k0 keys IH]; intros cs H k Hk; [destruct Hk|].
  destruct cs as [|c [|c' cs]]; try discriminate H. simpl in H.
  repeat (apply andb_true_iff in H; destruct H as [H ?]).
  destruct Hk as [<-|Hk].
  - exists c, c'. simpl. auto 10.
  - destruct (IH cs ltac:(assumption) k Hk) as [d [d' [Hd [Hd' Hr]]]]. exists d, d'. simpl. auto 10.
Qed.
End Cover.

(* An equality test that decides equality: of Z, of bool, of the lists of a type that has one, and of
   each inductive and record that a file of cases tests. *)
Class Same {A : Type} (eqb : A -> A -> bool) : Prop := same : forall a b, decides (a = b) (eqb a b).
#[global] Instance same_Z : Same Z.eqb.
Proof. intros a b. unfold decides. symmetry. apply Z.eqb_eq. Qed.
#[global] Instance same_bool : Same Bool.eqb.
Proof. intros a b. unfold decides. symmetry. apply eqb_true_iff. Qed.
#[global] Instance same_list {A : Type} (eqb : A -> A -> bool) {S : Same eqb} : Same (list_eqb eqb).
Proof. intros a b. apply d_list. exact S. Qed.
Lemma same_eq : forall {A : Type} (eqb : A -> A -> bool) {S : Same eqb} a b, eqb a b = true -> a = b.
Proof. intros A eqb S a b H. apply (S a b). exact H. Qed.
Lemma same_refl : forall {A : Type} (eqb : A -> A -> bool) {S : Same eqb} a, eqb a a = true.
Proof. intros A eqb S a. apply (S a a). reflexivity. Qed.
Lemma same_neq : forall {A : Type} (eqb : A -> A -> bool) {S : Same eqb} a b, eqb a b = false -> a <> b.
Proof. intros A eqb S a b H E. subst. rewrite (same_refl eqb b) in H. discriminate H. Qed.

(* A key is among the keys: each of its parts is in the list that the part ranges over. *)
Ltac in_keys :=
  lazymatch goal with
  | |- In _ (flat_map _ _) => apply in_flat_map; eexists; split; cycle 1; [ in_keys | ]
  | |- In _ (map _ _) => apply in_map_iff; eexists; split; [ reflexivity | ]
  | |- In _ [_] => left; reflexivity
  end.

(* Every table of n values from vals, the first value slowest; a list of values from vals is one of them, and so are
   the values of a function on a list and a table between two ends. *)
Fixpoint tables {A : Type} (n : nat) (vals : list A) : list (list A) :=
  match n with O => [[]] | S n => flat_map (fun v => map (cons v) (tables n vals)) vals end.
Lemma tables_all : forall {A : Type} (l vals : list A), (forall x, In x l -> In x vals) -> In l (tables (length l) vals).
Proof.
  induction l as [|x l IH]; intros vals H; [left; reflexivity|]. simpl.
  apply in_flat_map. exists x. split; [apply H; left; reflexivity|].
  apply in_map. apply IH. intros y Hy. apply H. right. exact Hy.
Qed.
Lemma tables_in : forall {A : Type} (f : Z -> A) vals l,
  (forall x, In x l -> In (f x) vals) -> In (map f l) (tables (length l) vals).
Proof.
  intros A f vals l H. rewrite <- (length_map f l). apply tables_all.
  intros y Hy. apply in_map_iff in Hy. destruct Hy as [x [<- Hx]]. apply H. exact Hx.
Qed.
Lemma table_in : forall {A : Type} a b (l vals : list A), is_table a b l -> (forall x, In x l -> In x vals) ->
  In l (tables (length (zr a b)) vals).
Proof. intros A a b l vals T H. unfold is_table in T. rewrite <- T. apply tables_all. exact H. Qed.

(* Every sequence of at most max values from vals: the shorter first, and those of one length as tables. *)
Definition seqs {A : Type} (max : Z) (vals : list A) : list (list A) :=
  flat_map (fun n => tables n vals) (seq 0 (S (Z.to_nat max))).
Lemma seqs_in : forall {A : Type} max (l vals : list A), len l <= max -> (forall x, In x l -> In x vals) ->
  In l (seqs max vals).
Proof.
  intros A max l vals L H. unfold seqs. apply in_flat_map. exists (length l).
  split; [apply in_seq; unfold len in L; lia | apply tables_all; exact H].
Qed.

(* Two tables of functions on one list that list_eqb finds equal: the functions agree on the list. *)
Lemma table_same : forall {A} (eqb : A -> A -> bool) (f g : Z -> A) l, (forall a b, eqb a b = true -> a = b) ->
  list_eqb eqb (map f l) (map g l) = true -> forall x, In x l -> f x = g x.
Proof.
  intros A eqb f g l E. induction l as [|y l IH]; intros H x Hx; [destruct Hx|]. simpl in H.
  apply andb_true_iff in H. destruct H as [H1 H2]. destruct Hx as [<-|Hx]; [apply E, H1 | apply IH; assumption].
Qed.

(* The facts of the context about the point x of a function or about the element x of a list. *)
Ltac key_at x :=
  repeat match goal with
  | H : forall y, _ |- _ => first [ add_once (H x ltac:(lia)) | add_once (H x ltac:(assumption)) ]
  end.
(* A record that may be absent: a case for its flag, with what the domain says in that case. *)
Ltac key_flag :=
  repeat match goal with H : (?b = true -> _) /\ (?b = false -> _) |- _ => destruct H end;
  try match goal with H : ?b = true -> _ |- _ => is_var b; destruct b end;
  repeat match goal with
  | H : true = true -> _ |- _ => specialize (H eq_refl)
  | H : false = false -> _ |- _ => specialize (H eq_refl)
  | H : true = false -> _ |- _ => clear H
  | H : false = true -> _ |- _ => clear H
  end.
(* key_in, after the intros and the unfolding of the keys and of the domains: a part of the key is in the list that
   the part ranges over. A truth value; a number in its range; a table, a list between two ends or a sequence,
   because each of its values is in the list of the values; a constructor of an enumeration; a value of an
   inductive, by its constructor and the arguments; a record, by its fields, or as the value that stands for none. *)
Ltac key_value :=
  let key_sum := (repeat first [ apply in_or_app; left; solve [ left; reflexivity | in_keys; key_value ]
                               | apply in_or_app; right ];
                  first [ left; reflexivity | in_keys; key_value ]) in
  first [ apply bools_in
        | apply zr_in; lia
        | simpl; rewrite zr_in; lia
        | cbn [In]; rewrite ?zr_in; lia
        | apply tables_in; let x := fresh "x" in let Hx := fresh in intros x Hx; apply zr_in in Hx; key_at x; key_value
        | apply table_in; [ assumption | let x := fresh "x" in let Hx := fresh in intros x Hx; key_at x; key_value ]
        | match goal with H : length ?v = length (zr _ _) |- In ?v (tables (length (zr _ _)) _) =>
            rewrite <- H; apply tables_all; let x := fresh "x" in let Hx := fresh in intros x Hx; key_at x; key_value end
        | apply seqs_in; [ first [ assumption | lia ]
                         | let x := fresh "x" in let Hx := fresh in intros x Hx; key_at x; key_value ]
        | solve [ match goal with |- In ?v _ => destruct v; simpl; tauto end ]
        | match goal with |- In ?v (_ ++ _) =>
            let r := fresh "r" in let E := fresh in
            remember v as r eqn:E in *; clear E; destruct r; cbn in * |-; repeat norm_flat; key_sum end
        | match goal with |- In ?v _ =>
            let r := fresh "r" in let E := fresh in
            remember v as r eqn:E in *; clear E; destruct r; cbn in * |-; key_flag; repeat norm_flat;
            first [ solve [ left; congruence ] | right; in_keys; key_value | in_keys; key_value ] end ].
Ltac key_script := repeat norm_flat; unfold Member in *; in_keys; key_value.

(* Cover, from the computation and the key's membership: what a matching case says, as equations,
   and what two cases that differ say, as inequalities. *)
Ltac cover_facts :=
  repeat match goal with
  | H : (_ && _)%bool = true |- _ => apply andb_true_iff in H; destruct H
  | H : (_ =? _) = true |- _ => apply Z.eqb_eq in H
  | H : Bool.eqb _ _ = true |- _ => apply eqb_prop in H
  | H : negb _ = true |- _ => apply negb_true_iff in H
  | H : (_ =? _) = false |- _ => apply Z.eqb_neq in H
  | H : Bool.eqb _ _ = false |- _ => apply eqb_false_iff in H
  | H : forallb _ _ = true |- _ => rewrite forallb_forall in H
  | H : list_eqb ?eqb (map _ ?l) (map _ ?l) = true |- _ =>
      let K := fresh in pose proof (table_same eqb _ _ _ (same_eq eqb) H) as K; clear H
  | H : map ?f ?l = map ?g ?l |- _ =>
      let K := fresh in pose proof (proj1 (@map_ext_in_iff _ _ f g l) H) as K; clear H
  | H : ?eqb ?a ?b = true |- _ => apply (same_eq eqb a b) in H
  | H : ?eqb ?a ?b = false |- _ => apply (same_neq eqb a b) in H
  end.
(* What the context says of a function at the point x of its domain. *)
Ltac cover_at x Hx :=
  repeat match goal with
  | K : forall y, In y _ -> _ |- _ => let Q := fresh in pose proof (K x Hx) as Q; cbv beta in Q; clear K
  end;
  cover_facts.
Ltac cover_leaf :=
  first [ exact I | reflexivity | assumption | congruence
        | let x := fresh "x" in let Hx := fresh in intros x Hx; apply zr_in in Hx; cover_at x Hx; cover_leaf ].
Ltac cover_event c M := destruct (snd c) eqn:?; cbv beta iota zeta in M; try discriminate M; cbv beta iota.
Ltac cover1_script found matches :=
  let c := fresh "c" in let Hc := fresh in let M := fresh in
  destruct found as [c [Hc M]]; exists c; unfold matches in M;
  cover_event c M; cover_facts; subst; repeat split; cover_leaf.
Ltac cover2_script found matches differ :=
  let c := fresh "c" in let c' := fresh "c" in
  let Hc := fresh in let Hc' := fresh in let M := fresh in let M' := fresh in let D := fresh in
  destruct found as [c [c' [Hc [Hc' [M [M' D]]]]]]; exists c, c'; unfold matches in M, M'; unfold differ in D;
  cover_event c M; cover_event c' M'; cover_facts; subst; repeat split; cover_leaf.

(* That an equality test of an enumeration or of a record decides equality. *)
Ltac same_script :=
  let a := fresh "a" in let b := fresh "b" in let H := fresh in
  match goal with |- Same ?f => unfold Same, decides, f end;
  intros a b; destruct a, b; cbn; split; intro H;
  first [ reflexivity | discriminate H | cover_facts; subst; reflexivity
        | injection H as; subst;
          repeat match goal with |- context [?f ?x ?x] => rewrite (same_refl f x) end; reflexivity ].

(* Intensional equality for subsets generated from a duplicate-free list via `UltraState.Finite.mem`:
   avoids functional extensionality when closing `Cover_<Arm>` on `Set`-typed event arguments. *)
Fixpoint subseq_of (k l : list Z) : bool :=
  match l with
  | [] => match k with [] => true | _ => false end
  | a :: l' =>
      match k with
      | b :: k' => if Z.eqb a b then subseq_of k' l' else subseq_of k l'
      | [] => true
      end
  end.

Lemma subseq_of_nil : forall l, subseq_of [] l = true.
Proof. intros []; reflexivity. Qed.

Lemma subseq_of_subsets : forall l k, subseq_of k l = true -> In k (subsets l).
Proof.
  induction l as [|a l IH]; intros k H; simpl in *.
  - destruct k; [left; reflexivity | discriminate].
  - apply in_app_iff. destruct k as [|b k'].
    + left. apply IH, subseq_of_nil.
    + destruct (Z.eqb a b) eqn:E.
      * apply Z.eqb_eq in E; subst. right. apply in_map, IH, H.
      * left. apply IH, H.
Qed.

Lemma subset_of_subseq : forall l k, subseq_of k l = true -> SubsetOf l (mem k).
Proof. intros l k H. exists k. split; [apply subseq_of_subsets, H | reflexivity]. Qed.

Lemma mem_false_not_in : forall l k a, ~ In a l -> In k (subsets l) -> mem k a = false.
Proof.
  intros l k a Hna Hk. destruct (mem k a) eqn:E; [|reflexivity].
  apply existsb_exists in E. destruct E as [y [Hy Ey]].
  apply Z.eqb_eq in Ey; subst. exfalso; apply Hna.
  exact (subsets_incl l k Hk _ Hy).
Qed.

Lemma subsets_mem_ext : forall l k1 k2, NoDup l -> In k1 (subsets l) -> In k2 (subsets l) ->
  (forall x, In x l -> mem k1 x = mem k2 x) -> k1 = k2.
Proof.
  induction l as [|a l IH]; intros k1 k2 Hnd H1 H2 Heq.
  - destruct H1 as [<-|[]]. destruct H2 as [<-|[]]. reflexivity.
  - inversion Hnd as [|? ? Hna Hnd']; subst.
    simpl in H1, H2. apply in_app_iff in H1; apply in_app_iff in H2.
    assert (Ha : mem k1 a = mem k2 a) by (apply Heq; left; reflexivity).
    destruct H1 as [H1|H1]; destruct H2 as [H2|H2].
    + apply IH; [exact Hnd' | exact H1 | exact H2 | intros x Hx; apply Heq; right; exact Hx].
    + apply in_map_iff in H2. destruct H2 as [j2 [<- Hj2]].
      rewrite (mem_false_not_in l k1 a Hna H1) in Ha.
      unfold mem in Ha. simpl in Ha. rewrite Z.eqb_refl in Ha. simpl in Ha. discriminate.
    + apply in_map_iff in H1. destruct H1 as [j1 [<- Hj1]].
      rewrite (mem_false_not_in l k2 a Hna H2) in Ha.
      unfold mem in Ha. simpl in Ha. rewrite Z.eqb_refl in Ha. simpl in Ha. discriminate.
    + apply in_map_iff in H1. apply in_map_iff in H2.
      destruct H1 as [j1 [<- Hj1]]. destruct H2 as [j2 [<- Hj2]].
      f_equal. apply IH; [exact Hnd' | exact Hj1 | exact Hj2|].
      intros x Hx. specialize (Heq x (or_intror Hx)).
      unfold mem in Heq. simpl in Heq.
      assert (Hne : (x =? a) = false) by (apply Z.eqb_neq; intro E; subst; exact (Hna Hx)).
      rewrite Hne in Heq. simpl in Heq. exact Heq.
Qed.

Lemma subset_of_ext : forall l f g, NoDup l -> SubsetOf l f -> SubsetOf l g ->
  (forall x, In x l -> f x = g x) -> f = g.
Proof.
  intros l f g Hnd [k1 [Hk1 ->]] [k2 [Hk2 ->]] Heq.
  f_equal. apply (subsets_mem_ext l k1 k2 Hnd Hk1 Hk2 Heq).
Qed.
