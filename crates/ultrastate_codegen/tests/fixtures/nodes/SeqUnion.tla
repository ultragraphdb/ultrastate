\* SPDX-License-Identifier: Apache-2.0
---- MODULE SeqUnion ----
(* A sequence of a union: its tag and its largest variant, a function of four values, make 5
   scalar values an item. 13108 of them hold more than a sequence struct holds. *)
EXTENDS Integers, Sequences, BoundedSeq

Item == [tag : {"Small"}, a : 0..1] \cup [tag : {"Large"}, b : [0..3 -> 0..1]]
Node == [q : BSeq(Item, 13108)]
Message == [tag : {"Set"}]
Event == Message
InitNode(p) == [q |-> <<>>]
Step(s, e) == CASE e.tag = "Set" -> [node |-> s, out |-> <<>>]
====
