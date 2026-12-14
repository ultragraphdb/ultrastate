\* SPDX-License-Identifier: Apache-2.0
---- MODULE OracleNode ----
\* A Node that does not evaluate.
EXTENDS Integers
VARIABLE x
Node == {1 \div 0}
Event == {"e"}
InitNode(p) == 0
Step(s, e) == [node |-> s, out |-> <<>>]
Init == x = 0
Next == x' = x
====
