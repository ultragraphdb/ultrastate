(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
(* Finite sets as lists, and propositions a Boolean function decides: what a
   translation's executable form is built from. A set of the specification is
   a predicate in the translation and a list here. *)
From Stdlib Require Import ZArith Lia List Bool.
From UltraState Require Import Ranges Majority Tactic.
Import ListNotations.
Open Scope Z_scope.

(* b decides P. *)
Definition decides (P : Prop) (b : bool) : Prop := P <-> b = true.

Lemma d_true : decides True true.
Proof. unfold decides. tauto. Qed.
Lemma d_false : decides False false.
Proof. unfold decides. split; [tauto | discriminate]. Qed.
Lemma d_bool : forall b, decides (b = true) b.
Proof. unfold decides. tauto. Qed.
Lemma d_negb : forall b, decides (b = false) (negb b).
Proof. unfold decides. intros []; simpl; split; congruence. Qed.
(* A proposition of another form that says the same. *)
Lemma d_same : forall P Q b, decides Q b -> (P <-> Q) -> decides P b.
Proof. unfold decides. tauto. Qed.
Lemma d_and : forall P Q a b, decides P a -> decides Q b -> decides (P /\ Q) (a && b).
Proof. unfold decides. intros. rewrite andb_true_iff. tauto. Qed.
Lemma d_or : forall P Q a b, decides P a -> decides Q b -> decides (P \/ Q) (a || b).
Proof. unfold decides. intros. rewrite orb_true_iff. tauto. Qed.
Lemma d_not : forall P a, decides P a -> decides (~ P) (negb a).
Proof. unfold decides. intros P a H. rewrite negb_true_iff, H. destruct a; split; congruence. Qed.
Lemma d_impl : forall P Q a b, decides P a -> decides Q b -> decides (P -> Q) (negb a || b).
Proof.
  unfold decides. intros P Q a b H1 H2. rewrite orb_true_iff, negb_true_iff, H1, H2.
  destruct a, b; intuition congruence.
Qed.
Lemma d_iff : forall P Q a b, decides P a -> decides Q b -> decides (P <-> Q) (Bool.eqb a b).
Proof. unfold decides. intros P Q a b H1 H2. rewrite H1, H2, eqb_true_iff. destruct a, b; intuition congruence. Qed.
Lemma d_eq : forall a b : Z, decides (a = b) (a =? b).
Proof. unfold decides. intros. symmetry. apply Z.eqb_eq. Qed.
Lemma d_lt : forall a b : Z, decides (a < b) (a <? b).
Proof. unfold decides. intros. symmetry. apply Z.ltb_lt. Qed.
Lemma d_le : forall a b : Z, decides (a <= b) (a <=? b).
Proof. unfold decides. intros. symmetry. apply Z.leb_le. Qed.
Lemma d_eq_bool : forall a b : bool, decides (a = b) (Bool.eqb a b).
Proof. unfold decides. intros. symmetry. apply eqb_true_iff. Qed.

Lemma d_all_range : forall (P : Z -> Prop) f lo hi, (forall x, decides (P x) (f x)) ->
  decides (forall x, lo <= x <= hi -> P x) (forallb f (zr lo hi)).
Proof.
  unfold decides. intros P f lo hi H. rewrite forallb_forall. split; intros G x Hx.
  - apply H, G, zr_in, Hx.
  - apply H, G, zr_in, Hx.
Qed.
Lemma d_ex_range : forall (P : Z -> Prop) f lo hi, (forall x, decides (P x) (f x)) ->
  decides (exists x, lo <= x <= hi /\ P x) (existsb f (zr lo hi)).
Proof.
  unfold decides. intros P f lo hi H. rewrite existsb_exists. split; intros [x [Hx Hp]]; exists x.
  - split; [apply zr_in, Hx | apply H, Hp].
  - split; [apply zr_in, Hx | apply H, Hp].
Qed.
Lemma d_all_member : forall N (P : Z -> Prop) f, (forall x, decides (P x) (f x)) ->
  decides (forall x, Member N x -> P x) (forallb f (members N)).
Proof. intros N P f H. unfold Member, members. apply d_all_range. exact H. Qed.
Lemma d_ex_member : forall N (P : Z -> Prop) f, (forall x, decides (P x) (f x)) ->
  decides (exists x, Member N x /\ P x) (existsb f (members N)).
Proof. intros N P f H. unfold Member, members. apply d_ex_range. exact H. Qed.
Lemma d_all_in : forall {A} (P : A -> Prop) f l, (forall x, decides (P x) (f x)) ->
  decides (forall x, In x l -> P x) (forallb f l).
Proof. unfold decides. intros A P f l H. rewrite forallb_forall. split; intros G x Hx; apply H, G, Hx. Qed.
Lemma d_ex_in : forall {A} (P : A -> Prop) f l, (forall x, decides (P x) (f x)) ->
  decides (exists x, In x l /\ P x) (existsb f l).
Proof. unfold decides. intros A P f l H. rewrite existsb_exists. split; intros [x [Hx Hp]]; exists x; split; auto; apply H, Hp. Qed.
Lemma d_in : forall {A} (eqb : A -> A -> bool), (forall a b, decides (a = b) (eqb a b)) ->
  forall x l, decides (In x l) (existsb (eqb x) l).
Proof.
  unfold decides. intros A eqb H x l. rewrite existsb_exists. split.
  - intros Hx. exists x. split; [exact Hx | apply H; reflexivity].
  - intros [y [Hy He]]. apply H in He. subst. exact Hy.
Qed.
Lemma d_maj : forall N (P : Z -> Prop) f, (forall x, decides (P x) (f x)) -> decides (MajP N P) (majb N f).
Proof.
  unfold decides. intros N P f H. split.
  - intros [l [Hd [Hm Hn]]]. unfold majb, card. apply Z.ltb_lt.
    assert (length l <= length (filter f (members N)))%nat; [|lia].
    apply NoDup_incl_length; [exact Hd|]. intros q Hq. destruct (Hm q Hq) as [H1 H2].
    apply filter_In. split; [apply members_in, H1 | apply H, H2].
  - intros Hb. apply maj_b in Hb. revert Hb. apply maj_mono. intros q _ Hq. apply H, Hq.
Qed.

(* Equality of pairs, options of the shapes a message or a history entry has. *)
Definition pair_eqb {A B} (f : A -> A -> bool) (g : B -> B -> bool) (x y : A * B) : bool :=
  f (fst x) (fst y) && g (snd x) (snd y).
Lemma d_pair : forall {A B} (f : A -> A -> bool) (g : B -> B -> bool),
  (forall a b, decides (a = b) (f a b)) -> (forall a b, decides (a = b) (g a b)) ->
  forall x y, decides (x = y) (pair_eqb f g x y).
Proof.
  unfold decides, pair_eqb. intros A B f g Hf Hg [a b] [c d]. simpl. rewrite andb_true_iff, <- Hf, <- Hg.
  split; [intros H; injection H; auto | intros [-> ->]; reflexivity].
Qed.
Fixpoint list_eqb {A} (f : A -> A -> bool) (x y : list A) : bool :=
  match x, y with
  | [], [] => true
  | a :: x, b :: y => f a b && list_eqb f x y
  | _, _ => false
  end.
Lemma d_list : forall {A} (f : A -> A -> bool), (forall a b, decides (a = b) (f a b)) ->
  forall x y, decides (x = y) (list_eqb f x y).
Proof.
  unfold decides. intros A f Hf. induction x as [|a x IH]; destruct y as [|b y]; simpl; try (split; congruence).
  rewrite andb_true_iff, <- Hf, <- IH. split; [intros H; injection H; auto | intros [-> ->]; reflexivity].
Qed.

(* SUBSET S as a set to choose from: each subset is one function, that of a
   list of its elements, so choosing a subset is choosing from a list. *)
Fixpoint subsets (l : list Z) : list (list Z) :=
  match l with [] => [[]] | x :: l => subsets l ++ map (cons x) (subsets l) end.
Definition mem (l : list Z) (x : Z) : bool := existsb (Z.eqb x) l.
Definition SubsetOf (l : list Z) (q : Z -> bool) : Prop := exists k, In k (subsets l) /\ q = mem k.
Lemma subsets_incl : forall l k, In k (subsets l) -> incl k l.
Proof.
  induction l as [|x l IH]; simpl; intros k H.
  - destruct H as [<-|[]]. intros y [].
  - apply in_app_iff in H. destruct H as [H|H]; [intros y Hy; right; apply (IH k H y Hy)|].
    apply in_map_iff in H. destruct H as [j [<- Hj]]. intros y [<-|Hy]; [left; reflexivity | right; apply (IH j Hj y Hy)].
Qed.
Lemma subset_of_in : forall l q, SubsetOf l q -> forall x, q x = true -> In x l.
Proof.
  intros l q [k [Hk ->]] x Hx. unfold mem in Hx. apply existsb_exists in Hx. destruct Hx as [y [Hy He]].
  apply Z.eqb_eq in He. subst. apply (subsets_incl l k Hk y Hy).
Qed.
(* Every subset is among them, up to its elements. *)
Lemma subset_of_all : forall l (f : Z -> bool), exists q, SubsetOf l q /\ forall x, q x = true <-> In x l /\ f x = true.
Proof.
  intros l f. exists (mem (filter f l)). split.
  - exists (filter f l). split; [|reflexivity]. induction l as [|x l IH]; simpl; [left; reflexivity|].
    apply in_app_iff. destruct (f x); [right; apply in_map, IH | left; exact IH].
  - intros x. unfold mem. rewrite existsb_exists. split.
    + intros [y [Hy He]]. apply Z.eqb_eq in He. subst. apply filter_In, Hy.
    + intros H. exists x. split; [apply filter_In, H | apply Z.eqb_refl].
Qed.

Lemma d_ex_subset : forall l (P : (Z -> bool) -> Prop) f, (forall k, In k (subsets l) -> decides (P (mem k)) (f k)) ->
  decides (exists q, SubsetOf l q /\ P q) (existsb f (subsets l)).
Proof.
  unfold decides. intros l P f H. rewrite existsb_exists. split.
  - intros [q [[k [Hk ->]] Hp]]. exists k. split; [exact Hk | apply (H k Hk), Hp].
  - intros [k [Hk Hf]]. exists (mem k). split; [exists k; auto | apply (H k Hk), Hf].
Qed.
Lemma d_all_subset : forall l (P : (Z -> bool) -> Prop) f, (forall k, In k (subsets l) -> decides (P (mem k)) (f k)) ->
  decides (forall q, SubsetOf l q -> P q) (forallb f (subsets l)).
Proof.
  unfold decides. intros l P f H. rewrite forallb_forall. split.
  - intros G k Hk. apply (H k Hk), G. exists k. auto.
  - intros G q [k [Hk ->]]. apply (H k Hk), (G k Hk).
Qed.

(* Two lists hold the same elements, as eqb tells them apart. *)
Definition covers {A} (eqb : A -> A -> bool) (k l : list A) : bool := forallb (fun x => existsb (eqb x) l) k.
Definition same_set {A} (eqb : A -> A -> bool) (k l : list A) : bool := covers eqb k l && covers eqb l k.

(* BOOLEAN as a list. *)
Definition bools : list bool := [false; true].
Lemma bools_in : forall b, In b bools.
Proof. intros []; simpl; auto. Qed.
Lemma subsets_of : forall l k, In k (subsets l) -> SubsetOf l (mem k).
Proof. intros l k H. exists k. auto. Qed.

(* An element is in a union of comprehensions: some list holds it, for values
   each of which its own domain holds. in_dom closes the domains. *)
Ltac in_dom :=
  first [ apply bools_in | apply zr_in; assumption | apply members_in; assumption | assumption
        | apply zr_in; unfold Member in *; lia | simpl; tauto
        | match goal with x : _ |- In ?x _ => destruct x; simpl; tauto end
        | apply in_app_iff; first [ left; in_dom | right; in_dom ]
        | simpl; intuition (subst; auto) ].
Ltac in_comprehension :=
  lazymatch goal with
  | |- In _ (flat_map _ _) => apply in_flat_map; eexists; split; cycle 1; [ in_comprehension | in_dom ]
  | |- In _ [_] => left; reflexivity
  end.
Ltac in_union :=
  repeat match goal with
  | H : _ /\ _ |- _ => destruct H
  | H : SubsetOf _ _ |- _ => destruct H as [? [? ->]]
  end;
  lazymatch goal with
  | |- In _ (_ ++ _) => apply in_app_iff; first [ left; in_comprehension | right; in_union ]
  | |- _ => in_comprehension
  end.
(* What an element of such a union is, with the domains of its values. *)
Ltac from_union :=
  repeat match goal with
  | H : In _ (_ ++ _) |- _ => apply in_app_iff in H; destruct H as [H|H]
  | H : In _ (flat_map _ _) |- _ => apply in_flat_map in H; destruct H as [? [? H]]
  | H : In _ [_] |- _ => destruct H as [H|[]]
  | H : In _ (zr _ _) |- _ => apply zr_in in H
  | H : In _ (members _) |- _ => apply members_in in H
  | H : In _ (subsets _) |- _ => apply subsets_of in H
  | H : _ = _ |- _ => progress subst
  end.
Ltac in_domains :=
  repeat match goal with |- _ /\ _ => split end; first [ exact I | assumption | unfold Member in *; lia ].

(* Decides a proposition by its structure, with a function of the same
   structure; eq closes the equality of a type the specification declares. *)
Ltac decide_step eq := first
    [ progress intros | eq
    | apply d_all_member | apply d_ex_member | apply d_all_range | apply d_ex_range
    | apply d_all_subset | apply d_ex_subset | apply d_all_in | apply d_ex_in
    | apply d_maj | apply d_and | apply d_or | apply d_not | apply d_impl | apply d_iff
    | apply d_true | apply d_false | apply d_eq | apply d_lt | apply d_le | apply d_bool | apply d_negb | apply d_eq_bool
    | apply d_in
    | match goal with |- decides (match ?e with _ => _ end) _ => destruct e end ].
Ltac decide_by eq := cbv zeta; repeat decide_step eq.

(* Equality of the values of an inductive type decided constructor by
   constructor. *)
Ltac equalities :=
  repeat match goal with
  | H : _ /\ _ |- _ => destruct H
  | H : (_ =? _) = true |- _ => apply Z.eqb_eq in H
  | H : Bool.eqb _ _ = true |- _ => apply eqb_prop in H
  end.
Ltac decide_constructors :=
  let a := fresh "a" in let b := fresh "b" in let H := fresh "H" in
  unfold decides; intros a b; destruct a, b; simpl; rewrite ?andb_true_iff; split; intro H; try discriminate;
  [ .. | equalities; congruence ];
  try (injection H; intros; subst; rewrite ?Z.eqb_refl, ?eqb_reflx; auto 9);
  equalities; congruence.
(* The same where the parts have types of their own, whose equality eq decides:
   two values are equal if their parts are. *)
Ltac decide_fields eq :=
  let a := fresh "a" in let b := fresh "b" in
  intros a b; destruct a, b; simpl;
  try (solve [ unfold decides; split; discriminate | unfold decides; tauto ]);
  (eapply d_same; [ repeat first [ progress intros | apply d_and | eq | apply d_eq | apply d_eq_bool ]
                  | split; [ let H := fresh "H" in intro H; injection H; intros; subst; repeat split
                           | intros; repeat match goal with H : _ /\ _ |- _ => destruct H end; subst; reflexivity ] ]).

(* Adds that an element of a listed subset is in the list. *)
Ltac sat_subset :=
  match goal with
  | H : SubsetOf ?l ?q, Hx : ?q ?x = true |- _ => add_once (subset_of_in l q H x Hx)
  | H : In _ (members _) |- _ => rewrite members_in in H
  | H : In _ (zr _ _) |- _ => rewrite zr_in in H
  end.
