\* SPDX-License-Identifier: Apache-2.0
---- MODULE ParamInstance ----
EXTENDS Integers
Node == [v : 0..2]
Message == [tag : {"Reset"}, to : 0..2]
Event == [tag : {"Inc"}] \cup Message
InitNode(p) == [v |-> 0]
I(k) == INSTANCE InstanceInner WITH K <- k
Step(s, e) ==
  CASE e.tag = "Inc" /\ I(Nat)!Op -> [node |-> s, out |-> <<>>]
    [] e.tag = "Reset" -> [node |-> [v |-> 0], out |-> <<>>]
====
