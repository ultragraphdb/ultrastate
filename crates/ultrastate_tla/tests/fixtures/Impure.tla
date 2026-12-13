\* SPDX-License-Identifier: Apache-2.0
---- MODULE Impure ----
EXTENDS Integers, TLC, Reals, Randomization
Node == [v : 0..2]
Message == [tag : {"Reset"}, to : 0..2]
Event == [tag : {"Inc"}] \cup Message
InitNode(p) == [v |-> 0]
Uses == <<RandomElement(0..2), JavaTime, TLCGet(1), TLCSet(1, 0)>>
More == <<\E n \in Any : n = 0, Infinity, RandomSubset(1, 0..2)>>
Step(s, e) ==
  CASE e.tag = "Inc" /\ Uses = Uses /\ More = More -> [node |-> s, out |-> <<>>]
    [] e.tag = "Reset" -> [node |-> [v |-> 0], out |-> <<>>]
====
