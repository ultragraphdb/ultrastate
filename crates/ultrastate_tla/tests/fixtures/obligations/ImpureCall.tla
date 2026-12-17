\* SPDX-License-Identifier: Apache-2.0
---- MODULE ImpureCall ----
\* The configuration replaces Get by Coin, whose value the field it reads does not decide.
\* The arm tests the value in a way that holds of each: its result never changes.
EXTENDS Integers, TLC
Node == [x : 0..1, y : 0..1]
Message == [tag : {"Note"}, v : 0..1]
Event == [tag : {"Go"}] \cup Message
Quiet(s) == [node |-> s, out |-> <<>>]
Get(t) == t.x
Coin(t) == RandomElement({t.x, 1 - t.x})
Step(s, e) ==
  CASE e.tag = "Go" -> IF Get(s) < 2 THEN Quiet(s) ELSE Quiet([s EXCEPT !.y = 0])
    [] e.tag = "Note" -> Quiet(s)
====
