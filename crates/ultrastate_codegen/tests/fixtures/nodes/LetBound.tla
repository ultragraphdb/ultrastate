\* SPDX-License-Identifier: Apache-2.0
---- MODULE LetBound ----
(* A quantifier over a range a LET defines. *)
EXTENDS NodeBase
InitNode(p) == [id |-> p, level |-> 0]
Send(s, m) == [node |-> s, out |-> <<m>>]
Low(l) == LET R == 0..1 IN \E y \in R : y = l
Step(s, e) == CASE e.tag = "Set" ->
  IF Low(e.l) THEN Send(s, [tag |-> "Set", l |-> 1]) ELSE Quiet(s)
====
