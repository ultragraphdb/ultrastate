(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
(* The specification-independent parts of the proof tactic. A specification's
   tactic file composes them with its own names: its constructors to inject,
   the predicates whose facts drive instantiation, the definitions to unfold,
   and its protocol-family lemmas. *)
From Stdlib Require Import ZArith Lia List Bool.
From UltraState Require Import Majority.
Import ListNotations.
Open Scope Z_scope.

(* One normalization step on booleans, comparisons and the logic of the
   context; fails when none applies. *)
Ltac norm_core :=
  match goal with
  | H : (_ =? _) = true |- _ => apply Z.eqb_eq in H
  | H : (_ =? _) = false |- _ => apply Z.eqb_neq in H
  | H : (_ <? _) = true |- _ => apply Z.ltb_lt in H
  | H : (_ <? _) = false |- _ => apply Z.ltb_ge in H
  | H : (_ <=? _) = true |- _ => apply Z.leb_le in H
  | H : (_ <=? _) = false |- _ => apply Z.leb_gt in H
  | H : (_ && _)%bool = true |- _ => apply andb_true_iff in H
  | H : (_ && _)%bool = false |- _ => apply andb_false_iff in H
  | H : (_ || _)%bool = true |- _ => apply orb_true_iff in H
  | H : (_ || _)%bool = false |- _ => apply orb_false_iff in H
  | H : negb _ = true |- _ => apply negb_true_iff in H
  | H : negb _ = false |- _ => apply negb_false_iff in H
  | H : _ /\ _ |- _ => destruct H
  | H : _ <-> _ |- _ => destruct H
  | H : exists _, _ |- _ => destruct H
  | H : _ \/ _ |- _ => destruct H
  | H : True |- _ => clear H
  | H : False |- _ => contradiction
  | H : In _ [] |- _ => destruct H
  | H : In _ (_ :: _) |- _ => simpl in H
  | H : (_, _) = (_, _) |- _ => injection H as
  end.

(* Adds a fact unless an equal one is in the context; instantiation consumes
   nothing, so a fact is never added twice. *)
Ltac add_once P :=
  let T := type of P in
  lazymatch goal with
  | _ : T |- _ => fail
  | _ => pose proof P
  end.

(* Instantiation of a universal over a unary predicate that is_unary names
   (the members, the network); any other predicate would grow the context. *)
Ltac sat_unary is_unary :=
  match goal with
  | H : forall x, ?R x -> _, Hx : ?R ?y |- _ => is_unary R; add_once (H y Hx)
  end.

(* Instantiation of universals over boolean sets, and the majority facts. *)
Ltac sat_core :=
  match goal with
  | H : forall q, ?f q = true -> _, Hx : ?f ?y = true |- _ => add_once (H y Hx)
  | H : subsetb ?n ?a ?b = true |- _ => add_once (subsetb_spec n a b H)
  | H : majb ?n ?f = true |- _ => add_once (maj_b n f H)
  end.

(* A universal whose first premise unifies with a fact in the context,
   whatever its arity; is_fact names the fact predicates (messages, history). *)
Ltac sat_arity is_fact :=
  match goal with
  | H : forall _, _, Hx : ?T |- _ => is_fact T;
      first [ add_once (H _ Hx) | add_once (H _ _ Hx) | add_once (H _ _ _ Hx)
            | add_once (H _ _ _ _ Hx) | add_once (H _ _ _ _ _ Hx) ]
  end.

Ltac sat_mp := match goal with H : ?A -> ?B, HA : ?A |- _ => add_once (H HA) end.

(* Drops a next-state equation whose function the goal and the other
   hypotheses no longer mention. *)
Ltac frame :=
  repeat match goal with
  | H : forall x, ?F ?s x <-> _ |- _ =>
      assert_fails (clear H; match goal with
                             | |- context [F s] => idtac
                             | _ : context [F s] |- _ => idtac end);
      clear H
  | H : forall a x, ?F ?s a x <-> _ |- _ =>
      assert_fails (clear H; match goal with
                             | |- context [F s] => idtac
                             | _ : context [F s] |- _ => idtac end);
      clear H
  | H : forall a k x, ?F ?s a k x <-> _ |- _ =>
      assert_fails (clear H; match goal with
                             | |- context [F s] => idtac
                             | _ : context [F s] |- _ => idtac end);
      clear H
  end.

Ltac split_ifs :=
  repeat match goal with
  | |- context [if ?c then _ else _] => destruct c eqn:?
  | H : context [if ?c then _ else _] |- _ => destruct c eqn:?
  end.

Ltac goal_apart :=
  repeat match goal with
  | |- _ /\ _ => split
  | |- forall _, _ => intro
  | |- ~ _ => intro
  | |- _ -> _ => intro
  end.

(* A bounded closer: every branch ends, so a failing goal fails fast. *)
Ltac close :=
  solve [ assumption | reflexivity | discriminate | contradiction | lia | congruence
        | (split; close) | (left; close) | (right; close) | (eexists; close) ].

(* The witness rule: the goal's first conjunct fixes the witness by
   unification against a hypothesis; k proves what remains. *)
Ltac witness k :=
  match goal with
  | |- exists _, _ /\ _ => match goal with H : _ |- _ => eexists; split; [exact H | k] end
  | |- exists _, (_ \/ _) => match goal with H : _ |- _ => eexists; left; exact H end
  | |- exists _, _ => match goal with H : _ |- _ => eexists; exact H end
  end.
