\* SPDX-License-Identifier: Apache-2.0
---- MODULE OpenDomain ----
(* A function over a set that reads a parameter. *)
EXTENDS NodeBase
InitNode(p) == [id |-> p, level |-> 0]
Send(s, m) == [node |-> s, out |-> <<m>>]
Flags(n) == [y \in 0..n |-> TRUE]
Step(s, e) == CASE e.tag = "Set" ->
  IF Flags(s.id)[0] THEN Send(s, [tag |-> "Set", l |-> 1]) ELSE Quiet(s)
====
