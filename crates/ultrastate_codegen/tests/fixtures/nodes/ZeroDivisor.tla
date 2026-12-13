\* SPDX-License-Identifier: Apache-2.0
---- MODULE ZeroDivisor ----
(* A remainder whose divisor may be zero. *)
EXTENDS NodeBase
InitNode(p) == [id |-> p, level |-> 0]
Step(s, e) == CASE e.tag = "Set" -> Quiet([s EXCEPT !.level = 5 % e.l])
====
