\* SPDX-License-Identifier: Apache-2.0
---- MODULE ClusterEnabled ----
EXTENDS Integers
VARIABLE count
TypeOK == count \in 0..2
Init == count = 0
Next == ENABLED (count' = 1) /\ count' = 1
====
