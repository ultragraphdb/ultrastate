(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
From Stdlib Require Import ZArith Lia List Bool Setoid.
From UltraState Require Import Ranges Majority Update Finite Cluster Tactic.
From Proof Require Import Spec Terms Facts.
Import ListNotations.
Open Scope Z_scope.

Ltac norm_spec :=
  match goal with
  | H : Bool.eqb _ _ = true |- _ => apply eqb_prop in H
  | H : Bool.eqb _ _ = false |- _ => apply eqb_false_iff in H
  | H : mkNode _ _ _ = mkNode _ _ _ |- _ => injection H as
  | H : Expired _ = Expired _ |- _ => injection H as
  | m : Message |- _ => destruct m
  end.
Ltac norm := repeat first [ norm_core | norm_spec ]; subst.
(* The same without cases: a domain with a sentinel is a disjunction, and each would
   double the goals; lia reads them as they are. *)
Ltac norm_whole := repeat first [ norm_flat | norm_spec ]; subst.
Ltac is_set R := fail.
Ltac is_fact T := fail.
Ltac is_unary R := first [ is_set R | match R with Member _ => idtac end ].
Ltac sat_facts := first [ sat_core | sat_subset | facts_known | sat_arity is_fact | sat_mp ].
Ltac saturate := repeat first [ sat_unary is_unary | sat_facts ].
(* Once the domains are unfolded: see sat_member. *)
Ltac saturate_again := repeat first [ sat_unary is_set | sat_member | sat_facts ].
Ltac next_state :=
  repeat match goal with
  | H : table ?s = _ |- context [table ?s] => rewrite H
  | H : table ?s = _, G : context [table ?s] |- _ => rewrite H in G
  end.
Ltac cases :=
  repeat progress (goal_apart; norm; frame; next_state;
     unfold InitNode, Step, AtTime, Disarmed, Armed, Quiet, Never, upd in *;
     simpl in *; split_ifs; norm).
Ltac discharge :=
  repeat match goal with
  | H : ?A -> ?B |- _ =>
      let HA := fresh in assert (HA : A) by (first [ assumption | unfold Member in *; close ]);
      specialize (H HA)
  end.
Ltac finish :=
  unfold MessageOK, NodeOK, Never in *;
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
Ltac begin_step := facts_first; unfold Assumptions, Take in *.
