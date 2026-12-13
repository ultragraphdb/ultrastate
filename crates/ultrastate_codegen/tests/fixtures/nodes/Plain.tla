\* SPDX-License-Identifier: Apache-2.0
---- MODULE Plain ----
(* A node without local events: its Event is its Message. *)
EXTENDS NodeBase
InitNode(p) == [id |-> p, level |-> 0]
Send(s, m) == [node |-> s, out |-> <<m>>]
Step(s, e) == CASE e.tag = "Set" ->
  IF e.l = 0 THEN Send(s, [tag |-> "Set", l |-> 1]) ELSE Quiet([s EXCEPT !.level = e.l])
====
