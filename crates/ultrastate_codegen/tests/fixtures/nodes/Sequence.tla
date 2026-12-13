\* SPDX-License-Identifier: Apache-2.0
---- MODULE Sequence ----
(* A sequence operator on a sequence no BSeq(S, n) declares. *)
EXTENDS NodeBase, Sequences
InitNode(p) == [id |-> p, level |-> 0]
Step(s, e) == CASE e.tag = "Set" -> Quiet([s EXCEPT !.level = Len(<<e.l>>)])
====
