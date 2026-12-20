From Stdlib Require Import ZArith Lia List Bool.
Require Import RaftTransfer.
Import ListNotations.
Open Scope Z_scope.

(* A tactic that knows the shape of every translated specification, and
   nothing about this one: take conjunctions, existentials and disjunctions
   apart, rewrite the next state's variables with what Take says of them,
   split every decidable test, and finish with arithmetic and congruence. *)
Ltac norm :=
  repeat match goal with
  | H : (_ =? _) = true |- _ => apply Z.eqb_eq in H
  | H : (_ =? _) = false |- _ => apply Z.eqb_neq in H
  | H : (_ && _)%bool = true |- _ => apply andb_true_iff in H
  | H : (_ && _)%bool = false |- _ => apply andb_false_iff in H
  | H : negb _ = true |- _ => apply negb_true_iff in H
  | H : negb _ = false |- _ => apply negb_false_iff in H
  | H : Bool.eqb _ _ = true |- _ => apply eqb_prop in H
  | H : Bool.eqb _ _ = false |- _ => apply eqb_false_iff in H
  | H : _ /\ _ |- _ => destruct H
  | H : _ <-> _ |- _ => destruct H
  | H : exists _, _ |- _ => destruct H
  | H : _ \/ _ |- _ => destruct H
  | H : True |- _ => clear H
  | H : False |- _ => contradiction
  | H : In _ [] |- _ => destruct H
  | H : In _ [_] |- _ => destruct H as [H | []]
  | H : mkNode _ _ _ _ _ = mkNode _ _ _ _ _ |- _ => injection H as
  | H : TimeoutNow _ _ = TimeoutNow _ _ |- _ => injection H as
  | H : (_, _) = (_, _) |- _ => injection H as
  | H : (_, _, _) = (_, _, _) |- _ => injection H as
  end.

Ltac next_state :=
  repeat match goal with
  | H : forall q, nodes ?s q = _ |- context [nodes ?s ?x] => rewrite (H x)
  | H : forall q, nodes ?s q = _, G : context [nodes ?s ?x] |- _ => rewrite (H x) in G
  | H : forall x, net ?s x <-> _, G : net ?s ?y |- _ => apply H in G
  | H : forall x, begun ?s x <-> _, G : begun ?s ?y |- _ => apply H in G
  | H : forall x, held ?s x <-> _, G : held ?s ?y |- _ => apply H in G
  | H : forall x, net ?s x <-> _ |- net ?s ?y => apply H
  | H : forall x, begun ?s x <-> _ |- begun ?s ?y => apply H
  | H : forall x, held ?s x <-> _ |- held ?s ?y => apply H
  end.

Ltac split_ifs :=
  repeat match goal with
  | |- context [if ?c then _ else _] => destruct c eqn:?
  | H : context [if ?c then _ else _] |- _ => destruct c eqn:?
  end.

Ltac finish := subst; simpl in *; try lia; try congruence; try tauto; eauto 6.

Ltac crush :=
  repeat (norm; next_state; unfold upd, Step, Quiet, Send, InitNode, Range, Nil in *;
          simpl in *; split_ifs; norm; subst); finish.
