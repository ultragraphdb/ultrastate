\* SPDX-License-Identifier: Apache-2.0
---- MODULE SeqRedefined ----
\* A BSeq other than BoundedSeq's: its sequences are never empty.
EXTENDS Integers
BSeq(S, n) == UNION {[1..k -> S] : k \in 1..n}
Node == [q : BSeq(0..1, 2)]
Message == [tag : {"M"}, v : 0..1]
Event == Message
InitNode(p) == [q |-> <<0>>]
Step(s, e) == CASE e.tag = "M" -> [node |-> s, out |-> <<>>]
====
