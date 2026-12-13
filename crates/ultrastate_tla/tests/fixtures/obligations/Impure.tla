\* SPDX-License-Identifier: Apache-2.0
---- MODULE Impure ----
\* The configuration replaces Get by Coin, whose value its arguments do not decide: the
\* analysis finds no read, and the sampled check of the read set finds the result changing.
EXTENDS Integers, TLC
Node == [x : 0..1, y : 0..1]
Message == [tag : {"Note"}, v : 0..1]
Event == [tag : {"Go"}] \cup Message
Quiet(s) == [node |-> s, out |-> <<>>]
Get(t) == 0
Coin(t) == RandomElement({0, 1})
Step(s, e) ==
  CASE e.tag = "Go" -> Quiet([s EXCEPT !.y = Get(s)])
    [] e.tag = "Note" -> Quiet(s)
====
