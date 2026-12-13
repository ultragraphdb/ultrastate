\* SPDX-License-Identifier: Apache-2.0
---- MODULE WideSet ----
(* A set filter over values a bitset does not hold. *)
EXTENDS NodeBase, FiniteSets
InitNode(p) == [id |-> p, level |-> 0]
Send(s, m) == [node |-> s, out |-> <<m>>]
Step(s, e) == CASE e.tag = "Set" ->
  IF e.l = 0 THEN Send(s, [tag |-> "Set", l |-> 1])
  ELSE Quiet([s EXCEPT !.level = Cardinality({y \in 0..64 : y >= e.l})])
====
