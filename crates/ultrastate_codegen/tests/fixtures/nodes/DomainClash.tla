\* SPDX-License-Identifier: Apache-2.0
---- MODULE DomainClash ----
(* Two definitions that print as the same domain constant. *)
EXTENDS NodeBase
lowLevel == 0..1
low_level == 0..2
InitNode(p) == [id |-> p, level |-> 0]
Send(s, m) == [node |-> s, out |-> <<m>>]
Step(s, e) == CASE e.tag = "Set" ->
  IF (\E y \in lowLevel : y = e.l) /\ (\E y \in low_level : y = e.l)
  THEN Send(s, [tag |-> "Set", l |-> 1]) ELSE Quiet(s)
====
