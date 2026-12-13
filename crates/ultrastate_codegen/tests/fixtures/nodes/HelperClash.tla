\* SPDX-License-Identifier: Apache-2.0
---- MODULE HelperClash ----
(* An operator that prints as the name of a helper. *)
EXTENDS NodeBase
Bit(l) == l + 1
InitNode(p) == [id |-> p, level |-> 0]
Send(s, m) == [node |-> s, out |-> <<m>>]
Step(s, e) == CASE e.tag = "Set" ->
  IF e.l = 0 THEN Send(s, [tag |-> "Set", l |-> 1]) ELSE Quiet([s EXCEPT !.level = Bit(e.l)])
====
