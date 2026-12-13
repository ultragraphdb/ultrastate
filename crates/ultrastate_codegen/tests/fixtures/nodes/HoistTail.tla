\* SPDX-License-Identifier: Apache-2.0
---- MODULE HoistTail ----
(* A repeated call whose name ends the name of another call. *)
EXTENDS NodeBase
InitNode(p) == [id |-> p, level |-> 0]
Send(s, m) == [node |-> s, out |-> <<m>>]
Top(s) == s.id
NTop(s) == s.id + 1
G(s) == Top(s) + Top(s) + NTop(s)
Step(s, e) == CASE e.tag = "Set" ->
  IF e.l = 0 THEN Send(s, [tag |-> "Set", l |-> 1]) ELSE Quiet([s EXCEPT !.level = G(s)])
====
