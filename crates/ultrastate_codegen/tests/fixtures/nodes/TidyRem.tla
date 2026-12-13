\* SPDX-License-Identifier: Apache-2.0
---- MODULE TidyRem ----
(* A comparison whose right operand ends in a remainder. *)
EXTENDS Integers
Node == [a : 0..100, b : 0..100, c : BOOLEAN]
Message == [tag : {"Set"}, l : 0..3]
Event == Message
InitNode(p) == [a |-> 0, b |-> 0, c |-> FALSE]
Quiet(s) == [node |-> s, out |-> <<>>]
Send(s, m) == [node |-> s, out |-> <<m>>]
Step(s, e) == CASE e.tag = "Set" ->
  IF e.l = 0 THEN Send(s, [tag |-> "Set", l |-> 1]) ELSE Quiet([s EXCEPT !.c = s.a < s.b % 300])
====
