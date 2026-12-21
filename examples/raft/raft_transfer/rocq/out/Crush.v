(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
From Stdlib Require Import ZArith Lia List Bool.
From UltraState Require Import Ranges Majority Update Finite Cluster Tactic.
From Proof Require Import Spec.
Import ListNotations.
Open Scope Z_scope.

Section Moves.
Context {C : Constants}.
(* A step without its guard, which no lemma needs. *)
Definition Moves (p : Z) (e : Event) (st st' : State) : Prop :=
  let r := Step (nodes st p) e in
  (forall q, nodes st' q = upd (nodes st) p (node r) q) /\
  (forall m, net st' m <-> net st m \/ In m (out r)) /\
  (forall x, begun st' x <->
     match e with
     | Transfer _ =>
         if negb (target (node r) =? target (nodes st p))
         then begun st x \/ x = (term (node r), p, target (node r)) else begun st x
     | _ => begun st x
     end) /\
  (forall x, held st' x <->
     match e with
     | Holds srv =>
         if srv =? target (nodes st p) then held st x \/ x = (term (nodes st p), srv) else held st x
     | _ => held st x
     end).
Lemma take_moves : forall p e st st', Take p e st st' -> Moves p e st st'.
Proof. intros p e st st' [_ H]. exact H. Qed.
End Moves.

(* The shared tactic with this specification's names. *)
Ltac norm_spec :=
  match goal with
  | H : Bool.eqb _ _ = true |- _ => apply eqb_prop in H
  | H : Bool.eqb _ _ = false |- _ => apply eqb_false_iff in H
  | H : mkNode _ _ _ _ _ = mkNode _ _ _ _ _ |- _ => injection H as
  | H : TimeoutNow _ _ = TimeoutNow _ _ |- _ => injection H as
  | m : Message |- _ => destruct m
  end.
Ltac norm := repeat first [ norm_core | norm_spec ]; subst.
Ltac is_unary R := match R with Member _ => idtac | net _ => idtac | begun _ => idtac | held _ => idtac end.
Ltac is_fact T := match T with net _ _ => idtac | begun _ _ => idtac | held _ _ => idtac end.
Ltac saturate := repeat first [ sat_unary is_unary | sat_arity is_fact | sat_mp ].
Ltac next_state :=
  repeat match goal with
  | H : forall q, nodes ?s q = _ |- context [nodes ?s ?x] => rewrite (H x)
  | H : forall q, nodes ?s q = _, G : context [nodes ?s ?x] |- _ => rewrite (H x) in G
  | H : nodes ?s ?x = _ |- context [nodes ?s ?x] => rewrite H
  | H : nodes ?s ?x = _, G : context [nodes ?s ?x] |- _ => rewrite H in G
  | H : forall x, net ?s x <-> _, G : net ?s _ |- _ => apply H in G
  | H : forall x, begun ?s x <-> _, G : begun ?s _ |- _ => apply H in G
  | H : forall x, held ?s x <-> _, G : held ?s _ |- _ => apply H in G
  | H : forall x, net ?s x <-> _ |- net ?s _ => apply H
  | H : forall x, begun ?s x <-> _ |- begun ?s _ => apply H
  | H : forall x, held ?s x <-> _ |- held ?s _ => apply H
  | H : forall x, ~ net ?s x, G : net ?s ?y |- _ => destruct (H y G)
  | H : forall x, ~ begun ?s x, G : begun ?s ?y |- _ => destruct (H y G)
  | H : forall x, ~ held ?s x, G : held ?s ?y |- _ => destruct (H y G)
  end.
Ltac discharge :=
  repeat match goal with
  | H : ?A -> ?B |- _ =>
      let HA := fresh in assert (HA : A) by (first [ assumption | unfold Member, Nil in *; close ]);
      specialize (H HA)
  end.
Ltac finish :=
  unfold NodeOK, MessageOK in *; norm; discharge; norm; unfold Member, Nil in *; simpl in *; close.
Ltac cases :=
  repeat progress (goal_apart; norm; next_state;
     unfold upd, Step, Quiet, Send, InitNode, Nil in *; simpl in *; split_ifs; norm).
Ltac crush := cases; try solve [ contradiction | congruence | discriminate ];
  saturate; norm; next_state; saturate; norm;
  try solve [ assumption | contradiction | congruence ]; finish.
