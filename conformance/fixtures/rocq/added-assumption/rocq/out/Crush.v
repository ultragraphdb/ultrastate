(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
From Stdlib Require Import ZArith Lia List Bool Setoid.
From UltraState Require Import Ranges Majority Update Finite Cluster Tactic.
From Proof Require Import Spec Terms.
Import ListNotations.
Open Scope Z_scope.

(* No Facts.v: nothing to add before a step is unfolded, nor while the hypotheses are
   instantiated, nor to close a goal. *)
Ltac facts_first := idtac.
Ltac facts_known := fail.
Ltac facts_close := fail.

Lemma Node_eqb_is : forall a b, decides (a = b) (Node_eqb a b).
Proof. unfold Node_eqb. decide_fields ltac:(first [ apply d_list ]). Qed.
Lemma Node_eqb_not : forall a b, Node_eqb a b = false -> a <> b.
Proof. intros a b H E. apply Node_eqb_is in E. congruence. Qed.
Ltac norm_spec :=
  match goal with
  | H : Bool.eqb _ _ = true |- _ => apply eqb_prop in H
  | H : Bool.eqb _ _ = false |- _ => apply eqb_false_iff in H
  | H : Node_eqb _ _ = true |- _ => apply Node_eqb_is in H
  | H : Node_eqb _ _ = false |- _ => apply Node_eqb_not in H
  | H : mkNode _ _ _ = mkNode _ _ _ |- _ => injection H as
  | H : Full _ _ = Full _ _ |- _ => injection H as
  | m : Message |- _ => destruct m
  end.
Ltac norm := repeat first [ norm_core | norm_spec ]; subst.
(* The same without cases: a domain with a sentinel is a disjunction, and each would
   double the goals; lia reads them as they are. *)
Ltac norm_whole := repeat first [ norm_flat | norm_spec ]; subst.
Ltac is_set R := match R with net _ => idtac | full _ => idtac end.
Ltac is_fact T := match T with net _ _ => idtac | full _ _ => idtac end.
Ltac is_unary R := first [ is_set R | match R with Member _ => idtac end ].
Ltac sat_facts := first [ sat_core | sat_subset | facts_known | sat_arity is_fact | sat_mp ].
Ltac saturate := repeat first [ sat_unary is_unary | sat_facts ].
(* Once the domains are unfolded: see sat_member. *)
Ltac saturate_again := repeat first [ sat_unary is_set | sat_member | sat_facts ].
Ltac next_state :=
  repeat match goal with
  | H : forall q1, nodes ?s q1 = _ |- context [nodes ?s ?x1] => rewrite (H x1)
  | H : forall q1, nodes ?s q1 = _, G : context [nodes ?s ?x1] |- _ => rewrite (H x1) in G
  | H : nodes ?s ?x1 = _ |- context [nodes ?s ?x1] => rewrite H
  | H : nodes ?s ?x1 = _, G : context [nodes ?s ?x1] |- _ => rewrite H in G
  | H : forall y, net ?s y <-> _, G : net ?s _ |- _ => apply H in G
  | H : forall y, net ?s y <-> _ |- net ?s _ => apply H
  | H : forall y, net ?s y <-> _ |- context [net ?s _] =>
      first [ rewrite !H | setoid_rewrite H ]
  | H : forall y, ~ net ?s y, G : net ?s ?y |- _ => destruct (H y G)
  | H : forall y, full ?s y <-> _, G : full ?s _ |- _ => apply H in G
  | H : forall y, full ?s y <-> _ |- full ?s _ => apply H
  | H : forall y, full ?s y <-> _ |- context [full ?s _] =>
      first [ rewrite !H | setoid_rewrite H ]
  | H : forall y, ~ full ?s y, G : full ?s ?y |- _ => destruct (H y G)
  end.
Ltac cases :=
  try match goal with H : N = 2 |- _ => rewrite H in * end;
  repeat progress (goal_apart; norm; frame; next_state;
     unfold InitNode, Step, Send, Quiet, Nil, upd, of_message, to_of in *;
     simpl in *; split_ifs; norm).
Ltac discharge :=
  repeat match goal with
  | H : ?A -> ?B |- _ =>
      let HA := fresh in assert (HA : A) by (first [ assumption | unfold Member in *; close ]);
      specialize (H HA)
  end.
Ltac finish :=
  unfold MessageOK, NodeOK, Nil in *;
  repeat progress (goal_apart; norm_whole; simpl in *; split_ifs);
  try solve [ assumption | contradiction | congruence | lia ];
  saturate_again; norm_whole; simpl in *; norm_whole; discharge; norm_whole;
  first [ facts_close
        | witness crush
        | match goal with |- _ \/ _ => first [ left; solve [ assumption | close ] | right; finish ] end
        | unfold Member in *; simpl in *; close ]
with crush :=
  cases; try solve [ contradiction | congruence | discriminate ];
  saturate; norm; next_state; saturate; norm;
  try solve [ assumption | contradiction | congruence ]; finish.
(* What the protocol's facts say of the step, before it is unfolded. *)
Ltac begin_step := facts_first; unfold Assumptions, Moves in *.
