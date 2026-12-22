(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
From Stdlib Require Import ZArith List Bool.
From UltraState Require Import Ranges Majority Update Finite Cluster.
Import ListNotations.
Open Scope Z_scope.

Class Constants := mkConstants { Slots : Z; MaxTime : Z }.
Abbreviation Slot := (Member Slots).

Record Node := mkNode { due : Z -> Z; first : Z; fresh : bool }.

Inductive Message :=
| Expired (slot : Z).

Inductive Event :=
| Arm (slot : Z) (time : Z)
| Disarm (slot : Z)
| Expire (now : Z).

Record NodeOut := mkOut { node : Node; out : list Message }.

Section Machine.
Context {C : Constants}.

(* Timers *)
Definition Never : Z := MaxTime + 1.
Definition Quiet (s : Node) : NodeOut := mkOut s [].
Definition Armed (s : Node) (x : Z) (t : Z) : NodeOut :=
  Quiet
    (mkNode (upd (due s) x t) (if t <? first s then t else first s)
        (fresh s && ((t <=? first s) || negb (due s x =? first s)))).
Definition Disarmed (s : Node) (x : Z) : NodeOut :=
  Quiet (mkNode (upd (due s) x Never) (first s) (fresh s && ((due s x =? Never) || negb (due s x =? first s)))).
Definition Earliest (s : Node) : Z :=
  choose (zr 0 Never)
    (fun t => existsb (fun x => due s x =? t) (members Slots) && forallb (fun x0 => t <=? due s x0) (members Slots)).
Definition AllAhead (s : Node) (now : Z) : bool := forallb (fun x => now <? due s x) (members Slots).
Definition Overdue (s : Node) (now : Z) : Z :=
  choose (members Slots)
    (fun x => (due s x <=? now) && forallb (fun y => negb (y <? x) || (now <? due s y)) (members Slots)).
Definition AtTime (s : Node) (now : Z) : NodeOut :=
  let first0 := if fresh s then first s else Earliest s in
  if (now <? first0) || AllAhead s now
  then Quiet (mkNode (due s) first0 true)
  else let x := Overdue s now in mkOut (mkNode (upd (due s) x Never) first0 false) [Expired x].
Definition Step (s : Node) (e : Event) : NodeOut :=
  match e with
  | Arm e_slot e_time => Armed s e_slot e_time
  | Disarm e_slot => Disarmed s e_slot
  | Expire e_now => AtTime s e_now
  end.
Definition InitNode : Node := mkNode (fun _ => Never) Never true.

(* The domains of the fields. *)
Definition NodeOK (a : Node) : Prop := (forall x, Slot x -> 0 <= due a x <= Never) /\ 0 <= first a <= Never.
Definition MessageOK (m : Message) : Prop :=
  match m with
  | Expired a1 => Slot a1
  end.
Definition EventOK (e : Event) : Prop :=
  match e with
  | Arm a1 a2 => Slot a1 /\ 0 <= a2 <= MaxTime
  | Disarm a1 => Slot a1
  | Expire a1 => 0 <= a1 <= MaxTime
  end.
(* Equality of nodes: field by field, a function's values on its domain. *)
Definition NodeEq (a b : Node) : Prop :=
  (forall x, Slot x -> due a x = due b x) /\ first a = first b /\ fresh a = fresh b.

(* The machine: its state, and a step by any event. *)
Record State := mkState { table : Node }.

Definition Init (st : State) : Prop := table st = InitNode.

Definition Take (e : Event) (st st' : State) : Prop := table st' = node (Step (table st) e).

Definition Next (st st' : State) : Prop := exists e, EventOK e /\ Take e st st'.

(* TimersInvariant *)
Definition FirstIsEarliest (st : State) : Prop :=
  fresh (table st) = true ->
  (exists x, Slot x /\ due (table st) x = first (table st)) /\
  (forall x0, Slot x0 -> first (table st) <= due (table st) x0).
Definition NoneEarlier (st : State) : Prop := forall x, Slot x -> first (table st) <= due (table st) x.

Definition Assumptions : Prop := (0 <= Slots /\ Slots <> 0) /\ 0 <= MaxTime.

End Machine.

Arguments Earliest : simpl never.
Arguments AllAhead : simpl never.
Arguments Overdue : simpl never.
