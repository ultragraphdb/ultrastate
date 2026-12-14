\* SPDX-License-Identifier: Apache-2.0
---- MODULE Unchecked ----
(* Generates, but an arm leaves Node: its obligations fail. *)
EXTENDS Integers
Node == [n : 0..3]
Message == [tag : {"Set"}, l : 0..3]
Event == Message
InitNode(p) == [n |-> 0]
Quiet(s) == [node |-> s, out |-> <<>>]
Step(s, e) == CASE e.tag = "Set" ->
  IF e.l = 0 THEN [node |-> s, out |-> <<e>>] ELSE Quiet([s EXCEPT !.n = e.l + 1])
====
