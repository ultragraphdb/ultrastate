\* SPDX-License-Identifier: Apache-2.0
---- MODULE NotANode ----
(* InitNode yields a level, not a Node. *)
EXTENDS NodeBase
InitNode(p) == p
Step(s, e) == CASE e.tag = "Set" -> Quiet([s EXCEPT !.level = e.l])
====
