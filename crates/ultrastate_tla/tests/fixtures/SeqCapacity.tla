\* SPDX-License-Identifier: Apache-2.0
---- MODULE SeqCapacity ----
\* A BSeq whose capacity reads the node.
EXTENDS Integers, Sequences, BoundedSeq
Node == [q : BSeq(0..1, 2)]
Message == [tag : {"M"}, v : 0..1]
Event == Message
InitNode(p) == [q |-> <<>>]
Step(s, e) ==
  CASE e.tag = "M" ->
         IF s.q \in BSeq(0..1, Len(s.q)) THEN [node |-> s, out |-> <<>>]
         ELSE [node |-> s, out |-> <<>>]
====
