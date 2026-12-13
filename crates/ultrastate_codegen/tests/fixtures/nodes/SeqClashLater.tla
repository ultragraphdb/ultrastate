\* SPDX-License-Identifier: Apache-2.0
---- MODULE SeqClashLater ----
(* A record named as a sequence struct that Node's fields meet before it. *)
EXTENDS Integers, Sequences, BoundedSeq
BoolSeq2 == [a : 0..1]
Node == [q : BSeq(BOOLEAN, 2), b : BoolSeq2]
Message == [tag : {"Set"}]
Event == Message
InitNode(p) == [q |-> <<>>, b |-> [a |-> 0]]
Step(s, e) == CASE e.tag = "Set" -> [node |-> s, out |-> <<>>]
====
