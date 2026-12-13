\* SPDX-License-Identifier: Apache-2.0
---- MODULE ClusterConflict ----
EXTENDS Integers
VARIABLE x
TypeOK == x \in 0..2 /\ x \in {"a"}
Init == x = 0
Next == x' = x
====
