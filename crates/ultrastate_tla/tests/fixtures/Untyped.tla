\* SPDX-License-Identifier: Apache-2.0
---- MODULE Untyped ----
EXTENDS Integers
CONSTANT Limit
VARIABLES count, other
TypeOK == count \in 0..Limit
Init == count = 0 /\ other = 0
Next == count' = count /\ other' = other
====
