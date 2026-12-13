\* SPDX-License-Identifier: Apache-2.0
---- MODULE TypesCases ----
EXTENDS Integers
CONSTANT Max
VARIABLES x, y, z
B == 0..2
Alias == B
Big == 0..5
Small == 0..1
Node == [v : Big, w : Alias, b : B, l : LET K == Max  D == 0..K IN D]
Message == [tag : {"M"}, to : B]
Event == [tag : {"E"}] \cup Message
XOK == x \in 0..2
TypeOK == x \in 0..9 /\ XOK /\ y \in Big /\ z \subseteq B /\ z \subseteq Alias
Init == x = 0 /\ y = 0 /\ z = {}
Next == UNCHANGED <<x, y, z>>
====
