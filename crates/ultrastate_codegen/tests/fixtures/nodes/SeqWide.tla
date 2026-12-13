\* SPDX-License-Identifier: Apache-2.0
---- MODULE SeqWide ----
(* A sequence of more scalar values than a sequence struct holds. *)
EXTENDS Integers, Sequences, BoundedSeq

Node == [q : BSeq(BOOLEAN, 70000)]
Message == [tag : {"Set"}]
Event == Message
InitNode(p) == [q |-> <<>>]
Step(s, e) == CASE e.tag = "Set" -> [node |-> s, out |-> <<>>]
====
