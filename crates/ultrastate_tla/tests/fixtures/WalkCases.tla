\* SPDX-License-Identifier: Apache-2.0
---- MODULE WalkCases ----
EXTENDS Integers, Sequences
CONSTANT G(_)
VARIABLE v
Node == [n : 0..2, name : STRING, log : Seq(0..1)]
Message == [tag : {"M"}, to : 0..2]
Event == [tag : {"Tick"}] \cup Message
InitNode(p) == [n |-> 0, name |-> "", log |-> <<>>]
Apply(F(_), i) == F(i)
Inc(i) == i + 1
Step(s, e) ==
  CASE e.tag = "Tick" -> [node |-> [s EXCEPT !.n = Apply(Inc, @)], out |-> <<>>]
    [] e.tag = "M" /\ G(1) = 1 /\ "a" \in STRING -> [node |-> s, out |-> <<>>]
    [] e.tag = "M" /\ (e.to \in {i + 1 : i \in 0..1}) -> [node |-> s, out |-> <<>>]
    [] OTHER -> [node |-> [s EXCEPT !.log = <<[i \in {1} |-> s.n][1]>>], out |-> <<>>]
====
