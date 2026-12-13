\* SPDX-License-Identifier: Apache-2.0
---- MODULE EmptyEvent ----
\* The tag Go has no event; its arm reads a field of 10^10 values.
EXTENDS Integers
Node == [f : [0..9 -> 0..9], g : 0..1]
Message == [tag : {"Note"}, v : 0..1]
Event == [tag : {"Go"}, n : 1..0] \cup [tag : {"Stop"}] \cup Message
Quiet(s) == [node |-> s, out |-> <<>>]
Step(s, e) ==
  CASE e.tag = "Go" -> Quiet([s EXCEPT !.g = s.f[0] % 2])
    [] e.tag = "Stop" -> Quiet(s)
    [] e.tag = "Note" -> Quiet(s)
====
