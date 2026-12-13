\* SPDX-License-Identifier: Apache-2.0
---- MODULE NegativeElement ----
(* A set literal with a negative element. *)
EXTENDS NodeBase
NoLevel == -1
InitNode(p) == [id |-> p, level |-> 0]
Send(s, m) == [node |-> s, out |-> <<m>>]
Step(s, e) == CASE e.tag = "Set" ->
  IF e.l \in {NoLevel, 9} THEN Send(s, [tag |-> "Set", l |-> 1]) ELSE Quiet(s)
====
