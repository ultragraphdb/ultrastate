\* SPDX-License-Identifier: Apache-2.0
---- MODULE SeqUnbounded ----
\* Sequences without a capacity, and of an unbounded set.
EXTENDS Integers, Sequences, BoundedSeq
Node == [q : Seq(0..1), r : BSeq(Nat, 2)]
Message == [tag : {"M"}, v : 0..1]
Event == Message
InitNode(p) == [q |-> <<>>, r |-> <<>>]
Step(s, e) == CASE e.tag = "M" -> [node |-> s, out |-> <<>>]
====
