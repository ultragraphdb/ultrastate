\* SPDX-License-Identifier: Apache-2.0
---- MODULE Powerset ----
(* SUBSET as a value. *)
EXTENDS NodeBase, FiniteSets
InitNode(p) == [id |-> p, level |-> 0]
Step(s, e) == CASE e.tag = "Set" -> Quiet([s EXCEPT !.level = Cardinality(SUBSET {e.l})])
====
