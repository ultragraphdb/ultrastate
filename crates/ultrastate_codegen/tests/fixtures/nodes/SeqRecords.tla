\* SPDX-License-Identifier: Apache-2.0
---- MODULE SeqRecords ----
(* Records of 6 scalar values each: a field, a function of two values and a sequence of two
   items and a length. 11000 of them hold more than a sequence struct holds. *)
EXTENDS Integers, Sequences, BoundedSeq

Pair == [a : 0..1, b : [0..1 -> BOOLEAN], c : BSeq(0..1, 2)]
Node == [q : BSeq(Pair, 11000)]
Message == [tag : {"Set"}]
Event == Message
InitNode(p) == [q |-> <<>>]
Step(s, e) == CASE e.tag = "Set" -> [node |-> s, out |-> <<>>]
====
