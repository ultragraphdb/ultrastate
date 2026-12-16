\* SPDX-License-Identifier: Apache-2.0
---- MODULE Literal ----
(* A remainder and a division of literals alone. *)
EXTENDS NodeBase
InitNode(p) == [id |-> p, level |-> (7 % 3) + ((-7) \div 2) + 4]
Send(s, m) == [node |-> s, out |-> <<m>>]
Step(s, e) == CASE e.tag = "Set" ->
  IF e.l = 0 THEN Send(s, [tag |-> "Set", l |-> (7 + 1) % 5]) ELSE Quiet(s)
====
