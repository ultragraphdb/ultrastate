\* SPDX-License-Identifier: Apache-2.0
---- MODULE OracleArity ----
\* A Step of one parameter.
VARIABLE x
Node == {0}
Event == {"e"}
InitNode(p) == 0
Step(s) == [node |-> s, out |-> <<>>]
Init == x = 0
Next == x' = x
====
