(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
(* A lease with a deadline. A server grants one client at a time the right to
   act, until a time that the grant states. A client whose clock has reached
   that time stops by itself, so the server can pass the lease on without
   hearing from a client that has failed. The clocks differ: before the server
   passes an unreleased lease on, it waits Drift longer than it granted. *)
From Stdlib Require Import ZArith List Bool.
From UltraState Require Import Cluster.
Import ListNotations.
Open Scope Z_scope.

(* The clients are 0..Clients-1. A grant lasts for Duration. A client's clock
   is at most Drift behind the server's, which runs from 0 to MaxTime. *)
Class Constants := mkConstants { Clients : Z; Duration : Z; Drift : Z; MaxTime : Z }.

(* The holder when no client has the lease. *)
Definition Nil : Z := -1.

(* The server: its clock, the client it last granted the lease to, and the
   time until which it did. *)
Record Node := mkNode { now : Z; holder : Z; deadline : Z }.

(* The server's answer: client may act while its clock is before until. *)
Record Grant := mkGrant { client : Z; until : Z }.

Inductive Event :=
| Tick (time : Z)       (* the server's clock shows time *)
| Acquire (client : Z)  (* a client asks for the lease, or to extend it *)
| Release (client : Z). (* a client has stopped acting and returns the lease *)

Record NodeOut := mkOut { node : Node; out : list Grant }.

Section Lease.
Context {C : Constants}.

(* The domain of every field. *)
Definition Client (c : Z) : Prop := 0 <= c < Clients.
Definition NodeOK (s : Node) : Prop :=
  0 <= now s <= MaxTime /\ (Client (holder s) \/ holder s = Nil) /\
  0 <= deadline s <= MaxTime + Duration.
Definition GrantOK (g : Grant) : Prop :=
  Client (client g) /\ 0 <= until g <= MaxTime + Duration.
Definition EventOK (e : Event) : Prop :=
  match e with
  | Tick t => 0 <= t <= MaxTime
  | Acquire c => Client c
  | Release c => Client c
  end.

(* The program. *)
Definition InitNode : Node := mkNode 0 Nil 0.
Definition Quiet (s : Node) : NodeOut := mkOut s [].

(* Whether the server may grant the lease to c. *)
Definition Free (s : Node) (c : Z) : bool :=
  (holder s =? Nil) || (holder s =? c) || (deadline s + Drift <=? now s).

Definition Step (s : Node) (e : Event) : NodeOut :=
  match e with
  | Tick t => if now s <? t then Quiet (mkNode t (holder s) (deadline s)) else Quiet s
  | Acquire c =>
      if Free s c
      then mkOut (mkNode (now s) c (now s + Duration)) [mkGrant c (now s + Duration)]
      else Quiet s
  | Release c => if holder s =? c then Quiet (mkNode (now s) Nil 0) else Quiet s
  end.

(* The server, and the grants it has made to clients that did not release the
   lease since. *)
Record State := mkState { server : Node; grants : Grant -> Prop }.

Definition Init (st : State) : Prop := server st = InitNode /\ forall g, ~ grants st g.

Definition Take (e : Event) (st st' : State) : Prop :=
  let r := Step (server st) e in
  server st' = node r /\
  (forall g, grants st' g <->
     match e with
     | Release c => grants st g /\ client g <> c
     | _ => grants st g \/ In g (out r)
     end).

Definition Next (st st' : State) : Prop := exists e, EventOK e /\ Take e st st'.

Definition Assumptions : Prop := 0 < Clients /\ 0 < Duration /\ Duration < 0 /\ 0 <= Drift /\ 0 <= MaxTime.

(* A client may act on the grant g at some time its clock can show. *)
Definition MayAct (st : State) (g : Grant) : Prop :=
  grants st g /\ exists clock, now (server st) - Drift <= clock < until g.

(* Safety: two clients never may act at once. *)
Definition OneHolder (st : State) : Prop :=
  forall g h, MayAct st g -> MayAct st h -> client g = client h.

(* Every field stays in its domain. *)
Definition TypeOK (st : State) : Prop :=
  NodeOK (server st) /\ forall g, grants st g -> GrantOK g.
End Lease.
