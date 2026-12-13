\* SPDX-License-Identifier: Apache-2.0
---- MODULE SeqNode ----
\* Sequences of a capacity: a field, and the step's result type.
EXTENDS Integers, Sequences, BoundedSeq
Cap == 2
Node == [q : BSeq(0..1, Cap), f : [0..1 -> BSeq(BOOLEAN, 1)]]
Message == [tag : {"M"}, v : 0..1]
Event == Message
NodeOut == [node : Node, out : BSeq(Message, Cap + 1)]
InitNode(p) == [q |-> <<>>, f |-> [i \in 0..1 |-> <<>>]]
Step(s, e) == CASE e.tag = "M" -> [node |-> s, out |-> <<e, e>>]
====
