\* SPDX-License-Identifier: Apache-2.0
---- MODULE SubstInstance ----
EXTENDS Integers
Node == [v : 0..2]
Message == [tag : {"Reset"}, to : 0..2]
Event == [tag : {"Inc"}] \cup Message
InitNode(p) == [v |-> 0]
J == INSTANCE InstanceInner WITH K <- Nat
Step(s, e) ==
  CASE e.tag = "Inc" /\ J!Op -> [node |-> s, out |-> <<>>]
    [] e.tag = "Reset" -> [node |-> [v |-> 0], out |-> <<>>]
====
