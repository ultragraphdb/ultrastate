\* SPDX-License-Identifier: Apache-2.0
---- MODULE SetMapBool ----
(* A set map of Booleans. *)
EXTENDS NodeBase
InitNode(p) == [id |-> p, level |-> 0]
Send(s, m) == [node |-> s, out |-> <<m>>]
Step(s, e) == CASE e.tag = "Set" ->
  IF {k = 0 : k \in 0..1} = {} THEN Send(s, [tag |-> "Set", l |-> 1]) ELSE Quiet(s)
====
