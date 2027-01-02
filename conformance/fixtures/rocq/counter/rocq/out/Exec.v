(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
From Stdlib Require Import ZArith Lia List Bool.
From UltraState Require Import Ranges Majority Update Finite Cluster.
From Proof Require Import Spec.
Import ListNotations.
Open Scope Z_scope.

Section Exec.
Context {C : Constants}.

Definition Message_eqb (a b : Message) : bool :=
  match a, b with
  | Full a1 a2, Full b1 b2 => (a1 =? b1) && (a2 =? b2)
  end.

Lemma Node_eqb_ok : forall a b, decides (a = b) (Node_eqb a b).
Proof. unfold Node_eqb. decide_fields ltac:(first [ apply d_pair | apply d_list ]). Qed.
Lemma NodeEq_ok : forall a b, decides (NodeEq a b) (Node_eqb a b).
Proof. intros. unfold NodeEq, Node_eqb. decide_by ltac:(first [ apply Node_eqb_ok | apply d_pair | apply d_list ]). Qed.
Lemma Message_eqb_ok : forall a b, decides (a = b) (Message_eqb a b).
Proof. decide_fields ltac:(first [ apply Node_eqb_ok | apply d_pair | apply d_list ]). Qed.
Ltac equal := first [ apply Node_eqb_ok | apply Message_eqb_ok | apply d_pair | apply d_list ].

(* A state whose sets are lists, and the state of the specification it stands for. *)
Record StateX := mkStateX { nodesX : Z -> Node; netX : list Message; fullX : list Z }.
Definition den (sx : StateX) : State :=
  mkState (nodesX sx) (fun y => In y (netX sx)) (fun y => In y (fullX sx)).
(* The same state: the same values and the same elements in each set. *)
Definition Same (a b : State) : Prop :=
  (forall q, Server q -> nodes a q = nodes b q) /\
  (forall y, net a y <-> net b y) /\
  (forall y, full a y <-> full b y).

Definition local_events : list Event :=
  [Tick] ++
  flat_map (fun a1 => [Tell a1]) (members N).

Definition initX : StateX := mkStateX (fun q => InitNode q) [] [].
Definition takeX (p : Z) (e : Event) (sx : StateX) : list StateX :=
  let r := Step (nodesX sx p) e in
  if negb (Node_eqb (node r) (nodesX sx p)) ||
     negb (forallb (fun m => existsb (Message_eqb m) (netX sx)) (out r))
  then [mkStateX (upd (nodesX sx) p (node r)) (netX sx ++ out r)
          match e with
          | Tell _ => if count (nodesX sx p) =? Max then fullX sx ++ [p] else fullX sx
          | _ => fullX sx
          end]
  else [].
Definition nextX (sx : StateX) : list StateX :=
  successors N local_events of_message to_of netX takeX sx.

(* The domain of each variable of StateX, unfolded in State order. *)
Definition StateXOK (sx : StateX) : Prop :=
  (forall q, Server q -> NodeOK (nodesX sx q)) /\
  (forall x, In x (netX sx) -> MessageOK x) /\
  (forall x, In x (fullX sx) -> Server x).

(* The two forms agree. *)
Lemma local_events_ok : forall e, LocalEventOK e <-> In e local_events.
Proof.
  intros e. unfold local_events. split.
  - destruct e; simpl LocalEventOK; intros H; try contradiction; in_union.
  - intros H. from_union; simpl; in_domains.
Qed.
Lemma guard_ok : forall p e sx, let r := Step (nodesX sx p) e in
  decides (~ NodeEq (node r) (nodesX sx p) \/ ~ (forall m, In m (out r) -> In m (netX sx)))
    (negb (Node_eqb (node r) (nodesX sx p)) ||
     negb (forallb (fun m => existsb (Message_eqb m) (netX sx)) (out r))).
Proof.
  intros. apply d_or; apply d_not; [apply NodeEq_ok|]. apply d_all_in. intros. apply d_in, Message_eqb_ok.
Qed.

Theorem init_ok : Init (den initX) /\ forall st, Init st -> Same st (den initX).
Proof.
  split; [unfold Init; simpl; conjuncts; auto|]. unfold Init, Same. simpl. intros st H.
  repeat match goal with H : _ /\ _ |- _ => destruct H end. conjuncts; initial.
Qed.
(* Every listed successor is one. *)
Lemma take_sound : forall p e sx y, In y (takeX p e sx) -> Take p e (den sx) (den y).
Proof.
  intros p e sx y H. unfold takeX in H.
  destruct (_ || _) eqn:G in H; [|destruct H]. apply (guard_ok p e sx) in G. destruct H as [<-|[]].
  unfold Take. split; [exact G|]. simpl. conjuncts; intros; [reflexivity | ..]; same_elements e.
Qed.
(* No other is one. *)
Lemma take_complete : forall p e sx st, Take p e (den sx) st -> exists y, In y (takeX p e sx) /\ Same st (den y).
Proof.
  intros p e sx st [G E]. unfold takeX. apply (guard_ok p e sx) in G. simpl in G. rewrite G.
  eexists. split; [left; reflexivity|]. unfold Same. simpl in *.
  repeat match goal with H : _ /\ _ |- _ => destruct H end.
  conjuncts; intros; rewrite_next; [reflexivity | ..]; same_elements e.
Qed.
Theorem next_sound : forall sx y, In y (nextX sx) -> Next (den sx) (den y).
Proof.
  intros sx y H. apply successors_in in H.
  destruct H as [p [Hp [[e [He H]]|[m [Hm [Ht H]]]]]]; exists p; (split; [exact Hp|]).
  - left. exists e. split; [apply local_events_ok, He | apply take_sound, H].
  - right. exists m. split; [exact Hm|]. split; [exact Ht | apply take_sound, H].
Qed.
Theorem next_complete : forall sx st, Next (den sx) st -> exists y, In y (nextX sx) /\ Same st (den y).
Proof.
  intros sx st [p [Hp [[e [He H]]|[m [Hm [Ht H]]]]]]; apply take_complete in H; destruct H as [y [Hy HS]]; exists y;
    (split; [apply successors_in; exists p; split; [exact Hp|] | exact HS]).
  - left. exists e. split; [apply local_events_ok, He | exact Hy].
  - right. exists m. auto.
Qed.

(* The properties, decided. *)
Definition HeardOfFullX (sx : StateX) : bool :=
  forallb (fun p => negb (negb (heard (nodesX sx p) =? Nil)) || (count (nodesX sx (heard (nodesX sx p))) =? Max))
    (members N).
Theorem HeardOfFull_ok : forall sx, decides (HeardOfFull (den sx)) (HeardOfFullX sx).
Proof. intros. unfold HeardOfFull, HeardOfFullX. cbn [nodes net full den]. decide_by ltac:(first [ equal ]). Qed.
Definition FullIsFullX (sx : StateX) : bool :=
  forallb (fun p => negb (existsb (Z.eqb p) (fullX sx)) || (count (nodesX sx p) =? Max)) (members N).
Theorem FullIsFull_ok : forall sx, decides (FullIsFull (den sx)) (FullIsFullX sx).
Proof. intros. unfold FullIsFull, FullIsFullX. cbn [nodes net full den]. decide_by ltac:(first [ apply HeardOfFull_ok | equal ]). Qed.
Definition AssumptionsX : bool := ((0 <=? N) && negb (N =? 0)) && (0 <=? Max).
Theorem Assumptions_ok : decides Assumptions AssumptionsX.
Proof. unfold Assumptions, AssumptionsX. decide_by equal. Qed.

(* Same states behave alike, and exploration covers Reachable. *)
Lemma Same_refl : forall a, Same a a.
Proof. intros a. unfold Same. conjuncts; intros; first [ reflexivity | tauto ]. Qed.
Lemma Same_sym : forall a b, Same a b -> Same b a.
Proof. intros a b H. unfold Same in *. destruct H as [H0 [H1 H2]]. conjuncts; intros; first [ symmetry; solve [ auto ] | match goal with K : _ |- _ => symmetry; eapply K; eassumption end | match goal with K : _ |- _ => apply iff_sym; eapply K; eassumption end ]. Qed.
Lemma Same_trans : forall a b c, Same a b -> Same b c -> Same a c.
Proof. intros a b c H1 H2. unfold Same in *. destruct H1 as [A0 [A1 A2]]. destruct H2 as [B0 [B1 B2]]. conjuncts; intros; first [ reflexivity | first [ etransitivity; [ eapply A0; eauto | eapply B0; eauto ] | etransitivity; [ apply A1 | apply B1 ] | etransitivity; [ apply A2 | apply B2 ] ] ]. Qed.

Local Ltac same_rewrite_b b HS0 HS1 HS2 :=
  repeat match goal with
  | |- context [nodes b ?i0] => rewrite <- (HS0 i0 ltac:(assumption))
  | H : context [nodes b ?i0] |- _ => tryif (first [ constr_eq H HS0 | constr_eq H HS1 | constr_eq H HS2 ]) then fail else rewrite <- (HS0 i0 ltac:(assumption)) in H
  | |- context [net b ?y] => rewrite <- (HS1 y)
  | H : context [net b ?y] |- _ => tryif (first [ constr_eq H HS0 | constr_eq H HS1 | constr_eq H HS2 ]) then fail else rewrite <- (HS1 y) in H
  | |- context [full b ?y] => rewrite <- (HS2 y)
  | H : context [full b ?y] |- _ => tryif (first [ constr_eq H HS0 | constr_eq H HS1 | constr_eq H HS2 ]) then fail else rewrite <- (HS2 y) in H
  end.

Local Ltac same_transfer_prop b HS0 HS1 HS2 Ha :=
  lazymatch goal with
  | |- ~ _ =>
    let h := fresh in intro h; apply Ha; same_transfer_prop b HS0 HS1 HS2 h
  | |- ?A -> ?B =>
    let h := fresh in intro h;
    lazymatch type of Ha with
    | ?A' -> _ =>
      let ha := fresh in
      assert (ha : A') by (same_transfer_prop b HS0 HS1 HS2 h);
      specialize (Ha ha); clear ha;
      same_transfer_prop b HS0 HS1 HS2 Ha
    | _ => same_rewrite_b b HS0 HS1 HS2; first [ exact Ha | tauto | congruence ]
    end
  | |- forall _, _ =>
    let x := fresh in intro x;
    specialize (Ha x);
    same_transfer_prop b HS0 HS1 HS2 Ha
  | |- _ /\ _ =>
    let h1 := fresh in let h2 := fresh in
    destruct Ha as [h1 h2];
    split; [ same_transfer_prop b HS0 HS1 HS2 h1 | same_transfer_prop b HS0 HS1 HS2 h2 ]
  | |- _ \/ _ =>
    let h1 := fresh in
    destruct Ha as [h1 | h1]; [ left; same_transfer_prop b HS0 HS1 HS2 h1 | right; same_transfer_prop b HS0 HS1 HS2 h1 ]
  | |- exists _, _ =>
    let x := fresh in let h1 := fresh in
    destruct Ha as [x h1];
    exists x;
    same_transfer_prop b HS0 HS1 HS2 h1
  | _ =>
    same_rewrite_b b HS0 HS1 HS2; first [ exact Ha | tauto | congruence ]
  end.

Theorem Next_same : forall a b a', Same a b -> Next a a' -> exists b', Next b b' /\ Same a' b'.
Proof.
  intros a b a' HS [p [Hp [[e [He HT]]|[m [Hm [Hto HT]]]]]].
  - set (rb := Step (nodes b p) e).
    exists (mkState (upd (nodes b) p (node rb)) (fun m => net b m \/ In m (out rb))
  (fun x =>
      match e with
      | Tell _ => if count (nodes b p) =? Max then full b x \/ x = p else full b x
      | _ => full b x
      end)).
    unfold Same in HS. destruct HS as [HS0 [HS1 HS2]].
    unfold Take in HT. cbn zeta in HT. destruct HT as [HT0 [HT1 [HT2 HT3]]].
    assert (Heq : nodes a p = nodes b p) by (apply HS0; exact Hp).
    assert (Hrb : Step (nodes a p) e = rb) by (unfold rb; rewrite Heq; reflexivity).
    split.
    + exists p. split; [exact Hp|]. left. exists e. split; [exact He|].
      unfold Take. cbn zeta. change (Step (nodes b p) e) with rb. rewrite <- Hrb.
      split.
      * destruct HT0 as [HG|HG]; [left; rewrite <- Heq; exact HG | right; intro H; apply HG; intros x Hx; apply HS1; apply H; exact Hx].
      * conjuncts; intros; first [ reflexivity | tauto ].
    + unfold Same. cbn zeta. simpl. conjuncts; intros.
      * rewrite HT1. unfold upd. destruct (q =? p); [rewrite Hrb; reflexivity | apply HS0; assumption].
      * rewrite HT2. rewrite Hrb. split; intros [Hx|Hx]; [left; apply HS1, Hx | right; exact Hx | left; apply HS1, Hx | right; exact Hx].
            * rewrite HT3. rewrite ?Hrb, ?Heq. destruct e; split_cases; simpl; first [ apply HS2; assumption | split; intros [HA|HA]; [ left; apply HS2; try assumption; exact HA | right; exact HA | left; apply HS2; try assumption; exact HA | right; exact HA ] | intuition (try (apply HS2; assumption)) ].

  - set (e := of_message m). set (rb := Step (nodes b p) e).
    exists (mkState (upd (nodes b) p (node rb)) (fun m => net b m \/ In m (out rb))
  (fun x =>
      match e with
      | Tell _ => if count (nodes b p) =? Max then full b x \/ x = p else full b x
      | _ => full b x
      end)).
    unfold Same in HS. destruct HS as [HS0 [HS1 HS2]].
    unfold Take in HT. cbn zeta in HT. fold e in HT. destruct HT as [HT0 [HT1 [HT2 HT3]]].
    assert (Heq : nodes a p = nodes b p) by (apply HS0; exact Hp).
    assert (Hrb : Step (nodes a p) e = rb) by (unfold rb; rewrite Heq; reflexivity).
    split.
    + exists p. split; [exact Hp|]. right. exists m. split; [apply HS1, Hm|]. split; [exact Hto|].
      unfold Take. cbn zeta. fold e. change (Step (nodes b p) e) with rb. rewrite <- Hrb.
      split.
      * destruct HT0 as [HG|HG]; [left; rewrite <- Heq; exact HG | right; intro H; apply HG; intros x Hx; apply HS1; apply H; exact Hx].
      * conjuncts; intros; first [ reflexivity | tauto ].
    + unfold Same. cbn zeta. simpl. conjuncts; intros.
      * rewrite HT1. unfold upd. destruct (q =? p); [rewrite Hrb; reflexivity | apply HS0; assumption].
      * rewrite HT2. rewrite Hrb. split; intros [Hx|Hx]; [left; apply HS1, Hx | right; exact Hx | left; apply HS1, Hx | right; exact Hx].
            * rewrite HT3. rewrite ?Hrb, ?Heq. destruct e; split_cases; simpl; first [ apply HS2; assumption | split; intros [HA|HA]; [ left; apply HS2; try assumption; exact HA | right; exact HA | left; apply HS2; try assumption; exact HA | right; exact HA ] | intuition (try (apply HS2; assumption)) ].

Qed.
Definition ReachableX (sx : StateX) : Prop :=
  Reachable (fun x => x = initX) (fun x y => In y (nextX x)) sx.

Lemma reachable_exec : forall st, Reachable Init Next st -> exists sx, ReachableX sx /\ Same st (den sx).
Proof.
  intros st H. induction H as [st HI | st st' _ [sx [HR HS]] HN].
  - exists initX. split; [apply RInit; reflexivity | exact (proj2 init_ok st HI)].
  - destruct (Next_same st (den sx) st' HS HN) as [b' [HN' HS']].
    destruct (next_complete sx b' HN') as [y [Hy HSy]].
    exists y. split; [exact (RNext _ _ sx y HR Hy) | exact (Same_trans st' b' (den y) HS' HSy)].
Qed.
(* HeardOfFull_same and HeardOfFull_explored are omitted: HeardOfFull reads a function of the state at an index that is no bound variable. *)
Theorem FullIsFull_same : forall a b, Same a b -> FullIsFull a -> FullIsFull b.
Proof.
  intros a b HS Ha. unfold Same in HS. destruct HS as [HS0 [HS1 HS2]]. unfold FullIsFull in *.
  same_transfer_prop b HS0 HS1 HS2 Ha.
Qed.
Theorem FullIsFull_explored : (forall sx, ReachableX sx -> FullIsFullX sx = true) -> forall st, Reachable Init Next st -> FullIsFull st.
Proof.
  intros Hall st HR. destruct (reachable_exec st HR) as [sx [HX HS]].
  eapply FullIsFull_same; [exact (Same_sym st (den sx) HS)|].
  apply FullIsFull_ok. apply Hall. exact HX.
Qed.

(* Decides whether every offered event that leaves the node and network unchanged keeps every history. *)
Definition still_at (p : Z) (e : Event) (sx : StateX) : bool :=
  let r := Step (nodesX sx p) e in
  negb (Node_eqb (node r) (nodesX sx p) &&
        forallb (fun m => existsb (Message_eqb m) (netX sx)) (out r)) ||
  ((let new_ := match e with
| Tell _ => if count (nodesX sx p) =? Max then fullX sx ++ [p] else fullX sx
| _ => fullX sx
end in forallb (fun y => existsb (Z.eqb y) (fullX sx)) new_ && forallb (fun y => existsb (Z.eqb y) new_) (fullX sx))).

Definition stillX (sx : StateX) : bool :=
  forallb (fun p =>
    forallb (fun e => still_at p e sx) local_events &&
    forallb (fun m => if to_of m =? p then still_at p (of_message m) sx else true) (netX sx))
    (members N).

Theorem stillX_ok : forall sx, stillX sx = true ->
  forall p e, Member N p ->
    (LocalEventOK e \/ exists m, In m (netX sx) /\ to_of m = p /\ e = of_message m) ->
    let r := Step (nodesX sx p) e in
    NodeEq (node r) (nodesX sx p) ->
    (forall m, In m (out r) -> In m (netX sx)) ->
    forall x, full (den sx) x <-> (match e with
| Tell _ => if count (nodes (den sx) p) =? Max then full (den sx) x \/ x = p else full (den sx) x
| _ => full (den sx) x
end).
Proof.
  intros sx Hstill p e Hp He r Hnode Hnet.
  unfold stillX in Hstill. rewrite forallb_forall in Hstill.
  specialize (Hstill p (proj2 (members_in N p) Hp)).
  apply andb_true_iff in Hstill. destruct Hstill as [Hloc Hmsg].
  assert (Hat : still_at p e sx = true).
  { destruct He as [He|[m [Hm [Hto ->]]]].
    - rewrite forallb_forall in Hloc. apply Hloc. apply local_events_ok, He.
    - rewrite forallb_forall in Hmsg. specialize (Hmsg m Hm).
      rewrite (proj2 (Z.eqb_eq _ _) Hto) in Hmsg. exact Hmsg. }
  unfold still_at in Hat. fold r in Hat.
  assert (Hquiet : Node_eqb (node r) (nodesX sx p) &&
                   forallb (fun m => existsb (Message_eqb m) (netX sx)) (out r) = true).
  { apply andb_true_iff. split.
    - apply NodeEq_ok. exact Hnode.
    - rewrite forallb_forall. intros m Hm. apply existsb_exists.
      exists m. split; [apply Hnet, Hm | apply Message_eqb_ok; reflexivity]. }
  rewrite Hquiet in Hat. simpl in Hat.
  repeat match goal with H : _ && _ = true |- _ => apply andb_true_iff in H; destruct H end.
  conjuncts; intros;
    repeat match goal with
    | H : forallb _ _ = true |- _ => rewrite forallb_forall in H
    end;
    repeat match goal with
    | H : forall _, In _ _ -> _ |- _ =>
        specialize (H _ ltac:(first [ apply members_in; assumption | apply zr_in; lia ]))
    end;
    first
      [ reflexivity
      | match goal with
        | H : ?f ?a ?b = true |- ?a' = ?b' =>
            first
              [ apply Z.eqb_eq in H; exact H
              | apply Bool.eqb_prop in H; exact H
              | let D := fresh in
                assert (D : decides (a = b) (f a b)) by
                  (repeat first [ equal | exact (iff_sym (Z.eqb_eq _ _)) | apply d_list | apply d_pair ]);
                apply D in H; exact H ]
        end
      | match goal with
        | HL : forall _, In _ ?new_ -> existsb _ ?old_ = true,
          HR : forall _, In _ ?old_ -> existsb _ ?new_ = true |- _ =>
            assert (Hsame : forall y, In y new_ <-> In y old_);
            [ intro y; split; intro Hy;
              [ specialize (HL y Hy); apply existsb_exists in HL;
                destruct HL as [? [? Heq]];
                first
                  [ apply Z.eqb_eq in Heq; subst
                  | apply Bool.eqb_prop in Heq; subst
                  | match type of Heq with ?f ?a ?b = true =>
                      let D := fresh in
                      assert (D : decides (a = b) (f a b)) by
                        (repeat first [ equal | exact (iff_sym (Z.eqb_eq _ _)) | apply d_list | apply d_pair ]);
                      apply D in Heq; subst
                    end ]; assumption
              | specialize (HR y Hy); apply existsb_exists in HR;
                destruct HR as [? [? Heq]];
                first
                  [ apply Z.eqb_eq in Heq; subst
                  | apply Bool.eqb_prop in Heq; subst
                  | match type of Heq with ?f ?a ?b = true =>
                      let D := fresh in
                      assert (D : decides (a = b) (f a b)) by
                        (repeat first [ equal | exact (iff_sym (Z.eqb_eq _ _)) | apply d_list | apply d_pair ]);
                      apply D in Heq; subst
                    end ]; assumption ]
            | specialize (Hsame x); destruct e; simpl in *; split_cases;
              repeat rewrite in_app_iff in Hsame; simpl in Hsame;
              (split; intro Hx; [ apply Hsame in Hx; intuition congruence | apply Hsame; intuition congruence ]) ]
        end ].
Qed.

End Exec.
