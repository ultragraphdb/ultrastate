(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
From Stdlib Require Import ZArith List Bool.
From UltraState Require Import Ranges Majority Update Finite Cluster.
Import ListNotations.
Open Scope Z_scope.

Class Constants := mkConstants { N : Z; Max : Z }.
Abbreviation Server := (Member N).

Record Node := mkNode { me : Z; count : Z; heard : Z }.
Definition Node_eqb (a b : Node) : bool := (me a =? me b) && ((count a =? count b) && (heard a =? heard b)).

Inductive Message :=
| Full (to : Z) (from : Z).

Inductive Event :=
| Tick
| Tell (server : Z)
| EvFull (to : Z) (from : Z).

(* The event that a message arrives as, and the node it is addressed to. *)
Definition of_message (m : Message) : Event :=
  match m with
  | Full a1 a2 => EvFull a1 a2
  end.
Definition to_of (m : Message) : Z :=
  match m with
  | Full a _ => a
  end.

Record NodeOut := mkOut { node : Node; out : list Message }.

Section Machine.
Context {C : Constants}.

(* Counter *)
Definition Nil : Z := -1.
Definition Quiet (s : Node) : NodeOut := mkOut s [].
Definition Send (s : Node) (m : Message) : NodeOut := mkOut s [m].
Definition Step (s : Node) (e : Event) : NodeOut :=
  match e with
  | Tick => if count s <? Max then Quiet (mkNode (me s) (count s + 1) (heard s)) else Quiet s
  | Tell e_server => if count s =? Max then Send s (Full e_server (me s)) else Quiet s
  | EvFull _ e_from => if heard s =? Nil then Quiet (mkNode (me s) (count s) e_from) else Quiet s
  end.
Definition InitNode (p : Z) : Node := mkNode p 0 Nil.

(* The domains of the fields. *)
Definition NodeOK (a : Node) : Prop := Server (me a) /\ 0 <= count a <= Max /\ (Server (heard a) \/ heard a = Nil).
Definition MessageOK (m : Message) : Prop :=
  match m with
  | Full a1 a2 => Server a1 /\ Server a2
  end.
Definition LocalEventOK (e : Event) : Prop :=
  match e with
  | Tick => True
  | Tell a1 => Server a1
  | _ => False
  end.
(* Equality of nodes: field by field, a function's values on its domain. *)
Definition NodeEq (a b : Node) : Prop := me a = me b /\ count a = count b /\ heard a = heard b.

(* The cluster *)
Record State := mkState { nodes : Z -> Node; net : Message -> Prop; full : Z -> Prop }.

Definition Init (st : State) : Prop :=
  (forall q, Server q -> nodes st q = InitNode q) /\ (forall m, ~ net st m) /\ (forall x, ~ full st x).

Definition Take (p : Z) (e : Event) (st st' : State) : Prop :=
  let r := Step (nodes st p) e in
  (~ NodeEq (node r) (nodes st p) \/ ~ (forall m, In m (out r) -> net st m)) /\
  (forall q, nodes st' q = upd (nodes st) p (node r) q) /\
  (forall m, net st' m <-> net st m \/ In m (out r)) /\
  (forall x,
      full st' x <->
        match e with
        | Tell _ => if count (nodes st p) =? Max then full st x \/ x = p else full st x
        | Tick => full st x \/ (exists m, net st m /\ x = p)
        | _ => full st x
        end).

Definition Next (st st' : State) : Prop :=
  exists p, Server p /\
    ((exists e, LocalEventOK e /\ Take p e st st') \/
     (exists m, net st m /\ to_of m = p /\ Take p (of_message m) st st')).

(* CounterCluster *)
Definition HeardOfFull (st : State) : Prop :=
  forall p, Server p -> heard (nodes st p) <> Nil -> count (nodes st (heard (nodes st p))) = Max.
Definition FullIsFull (st : State) : Prop := forall p, Server p -> full st p -> count (nodes st p) = Max.

Definition Assumptions : Prop := (0 <= N /\ N <> 0) /\ 0 <= Max.

End Machine.
