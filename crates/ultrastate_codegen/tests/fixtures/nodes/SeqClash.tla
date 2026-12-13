\* SPDX-License-Identifier: Apache-2.0
---- MODULE SeqClash ----
(* A sequence named as another type. *)
EXTENDS Integers, Sequences, BoundedSeq
BoolSeq2 == [a : 0..1]
Node == [b : BoolSeq2, q : BSeq(BOOLEAN, 2)]
Message == [tag : {"Set"}]
Event == Message
InitNode(p) == [q |-> <<>>, b |-> [a |-> 0]]
Step(s, e) == CASE e.tag = "Set" -> [node |-> s, out |-> <<>>]
====
