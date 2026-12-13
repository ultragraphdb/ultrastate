\* SPDX-License-Identifier: Apache-2.0
---- MODULE ManyResults ----
\* Id has a distinct result for each of the 10^6 values of f.
EXTENDS Integers
Node == [f : [0..5 -> 0..9], g : 0..1]
Message == [tag : {"Note"}, v : 0..1]
Event == [tag : {"Go"}] \cup Message
Quiet(s) == [node |-> s, out |-> <<>>]
Id(s) == s.f
Step(s, e) ==
  CASE e.tag = "Go" -> Quiet([s EXCEPT !.g = IF Id(s)[0] = 0 THEN 0 ELSE 1])
    [] e.tag = "Note" -> Quiet(s)
====
