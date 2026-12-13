\* SPDX-License-Identifier: Apache-2.0
---- MODULE ClusterTemporal ----
EXTENDS Integers
VARIABLE count
Init == [][count' = 1]_count
Next == <<count' = count>>_count
TypeOK == WF_count(count' = count)
====
