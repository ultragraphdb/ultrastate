\* SPDX-License-Identifier: Apache-2.0
---- MODULE Counter ----
EXTENDS Integers
CONSTANT Limit
VARIABLE count
TypeOK == count \in 0..Limit
Init == count = 0
Next == count < Limit /\ count' = count + 1
====
