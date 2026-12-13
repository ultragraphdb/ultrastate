\* SPDX-License-Identifier: Apache-2.0
---- MODULE Recursive ----
(* A recursive operator. *)
EXTENDS NodeBase
InitNode(p) == [id |-> p, level |-> 0]
RECURSIVE Sum(_)
Sum(k) == IF k <= 0 THEN 0 ELSE 1 + Sum(k - 1)
Step(s, e) == CASE e.tag = "Set" -> Quiet([s EXCEPT !.level = Sum(e.l)])
====
