\* SPDX-License-Identifier: Apache-2.0
---- MODULE OracleCases ----
\* A counter whose Init and InitNode(0) fail, with definitions that cannot be applied to values.
EXTENDS Integers
CONSTANT Limit
VARIABLE x
Node == 0..Limit
Event == {"inc"}
InitNode(p) == Limit \div p
Step(s, e) == [node |-> s + 1, out |-> <<>>]
Init == x = Limit \div 0
Next == x < Limit /\ x' = x + 1
Squares[n \in 0..2] == n * n
Twice(Op(_), v) == Op(Op(v))
Replaced == 1
MCReplaced == 2
====
