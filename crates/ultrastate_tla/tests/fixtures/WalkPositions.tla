\* SPDX-License-Identifier: Apache-2.0
---- MODULE WalkPositions ----
EXTENDS Integers, Sequences
Node == [n : 0..2]
Message == [tag : {"M"}, to : 0..2]
Event == Message
InitNode(p) == [n |-> 0]
Id(x) == x
A1(f) == [f EXCEPT ![Nat] = 1]
A2(x) == CASE x = 1 -> 1 [] OTHER -> Nat
A3[i \in Nat] == i
A4 == CHOOSE i \in Nat : TRUE
A5 == {i \in Nat : TRUE}
A6 == [Nat -> {1}]
A7 == Id(Nat)
A8 == [f : Seq(Nat)]
A9 == \E i : i \in Nat
A10(f) == f[Nat]
Uses == <<A1(1), A2(1), A3, A4, A5, A6, A7, A8, A9, A10(1)>>
Step(s, e) == CASE e.tag = "M" /\ Uses = Uses -> [node |-> s, out |-> <<>>]
====
