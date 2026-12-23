(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
From Stdlib Require Import ZArith List Bool.
From UltraState Require Import Ranges Majority Update Finite Cluster.
Import ListNotations.
Open Scope Z_scope.

(* RaftTransfer *)
Class Constants := mkConstants { N : Z; MaxTerm : Z; Buggy : bool }.

Abbreviation Server := (Member N).
Definition Nil : Z := -1.

Record Node := mkNode { me : Z; term : Z; leads : bool; target : Z; stand : bool }.

Inductive Message :=
| TimeoutNow (to : Z) (term : Z).

Inductive Event :=
| Raft (term : Z) (leads : bool)
| Transfer (server : Z)
| Holds (server : Z)
| Abort
| Restart
| EvTimeoutNow (to : Z) (term : Z).

Definition of_message (m : Message) : Event :=
  match m with TimeoutNow to t => EvTimeoutNow to t end.
Definition to_of (m : Message) : Z :=
  match m with TimeoutNow to _ => to end.

Record NodeOut := mkOut { node : Node; out : list Message }.

Section Machine.
Context {C : Constants}.

Definition NodeOK (s : Node) : Prop :=
  Server (me s) /\ 0 <= term s <= MaxTerm /\ (Server (target s) \/ target s = Nil).
Definition MessageOK (m : Message) : Prop :=
  match m with TimeoutNow to t => Server to /\ 0 <= t <= MaxTerm end.
Definition LocalEventOK (e : Event) : Prop :=
  match e with
  | Raft t _ => 0 <= t <= MaxTerm
  | Transfer srv => Server srv
  | Holds srv => Server srv
  | Abort => True
  | Restart => True
  | EvTimeoutNow _ _ => False
  end.
(* Equality of nodes, field by field. *)
Definition NodeEq (a b : Node) : Prop :=
  me a = me b /\ term a = term b /\ leads a = leads b /\ target a = target b /\ stand a = stand b.

Definition InitNode (p : Z) : Node := mkNode p 0 false Nil false.
Definition Quiet (s : Node) : NodeOut := mkOut s [].
Definition Send (s : Node) (m : Message) : NodeOut := mkOut s [m].

Definition Step (s : Node) (e : Event) : NodeOut :=
  match e with
  | Raft t l =>
      if (t =? term s) && Bool.eqb l (leads s) then Quiet s
      else Quiet (mkNode (me s) t l (if Buggy then target s else Nil) false)
  | Transfer srv =>
      if leads s && (target s =? Nil) && negb (srv =? me s)
      then Quiet (mkNode (me s) (term s) (leads s) srv (stand s))
      else Quiet s
  | Holds srv =>
      if leads s && (target s =? srv) then Send s (TimeoutNow srv (term s)) else Quiet s
  | Abort => Quiet (mkNode (me s) (term s) (leads s) Nil (stand s))
  | EvTimeoutNow _ t =>
      if (t =? term s) && negb (leads s)
      then Quiet (mkNode (me s) (term s) (leads s) (target s) true) else Quiet s
  | Restart => Quiet (InitNode (me s))
  end.

(* RaftTransferCluster *)
Record State := mkState {
  nodes : Z -> Node;
  net : Message -> Prop;
  begun : Z * Z * Z -> Prop;
  held : Z * Z -> Prop }.

Definition TypeOK (st : State) : Prop :=
  (forall p, Server p -> NodeOK (nodes st p)) /\
  (forall m, net st m -> MessageOK m) /\
  (forall a b c, begun st (a, b, c) -> 0 <= a <= MaxTerm /\ Server b /\ Server c) /\
  (forall a b, held st (a, b) -> 0 <= a <= MaxTerm /\ Server b).

Definition Init (st : State) : Prop :=
  (forall p, Server p -> nodes st p = InitNode p) /\
  (forall m, ~ net st m) /\
  (forall x, ~ begun st x) /\
  (forall x, ~ held st x).

Definition Take (p : Z) (e : Event) (st st' : State) : Prop :=
  let r := Step (nodes st p) e in
  (~ NodeEq (node r) (nodes st p) \/ ~ (forall m, In m (out r) -> net st m)) /\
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

Definition Next (st st' : State) : Prop :=
  exists p, Server p /\
    ((exists e, LocalEventOK e /\ Take p e st st') \/
     (exists m, net st m /\ to_of m = p /\ Take p (of_message m) st st')).

Definition EndsWithItsTerm (st : State) : Prop :=
  forall p, Server p -> target (nodes st p) <> Nil ->
    leads (nodes st p) = true /\ begun st (term (nodes st p), p, target (nodes st p)).

Definition StandsWhenReady (st : State) : Prop :=
  forall p, Server p -> stand (nodes st p) = true -> held st (term (nodes st p), p).

(* RaftTransferInvariant *)
Definition Assumptions : Prop := (0 <= N /\ N <> 0) /\ 0 <= MaxTerm /\ Buggy = false.
End Machine.
