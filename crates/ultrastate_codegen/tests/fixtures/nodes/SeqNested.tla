\* SPDX-License-Identifier: Apache-2.0
---- MODULE SeqNested ----
(* A sequence of sequences. *)
EXTENDS Integers, Sequences, BoundedSeq

Node == [q : BSeq(BSeq(0..1, 1), 2)]
Message == [tag : {"Set"}]
Event == Message
InitNode(p) == [q |-> <<>>]
Step(s, e) == CASE e.tag = "Set" -> [node |-> s, out |-> <<>>]
====
