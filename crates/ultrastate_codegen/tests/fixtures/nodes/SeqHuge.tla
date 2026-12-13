\* SPDX-License-Identifier: Apache-2.0
---- MODULE SeqHuge ----
(* Sequences of sequences whose items hold more scalar values than a sequence struct holds. *)
EXTENDS Integers, Sequences, BoundedSeq

Node == [q : BSeq(BSeq(0..1, 300), 300)]
Message == [tag : {"Set"}]
Event == Message
InitNode(p) == [q |-> <<>>]
Step(s, e) == CASE e.tag = "Set" -> [node |-> s, out |-> <<>>]
====
