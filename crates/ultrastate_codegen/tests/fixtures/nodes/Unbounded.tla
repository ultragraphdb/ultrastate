\* SPDX-License-Identifier: Apache-2.0
---- MODULE Unbounded ----
(* A quantifier over all values. *)
EXTENDS NodeBase
InitNode(p) == [id |-> p, level |-> 0]
Step(s, e) == CASE e.tag = "Set" -> IF \E v : v = e.l THEN Quiet(s) ELSE Quiet(s)
====
